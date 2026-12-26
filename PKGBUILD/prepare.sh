#!/usr/bin/env bash

set -euo pipefail

ROOT_DIR=$(git rev-parse --show-toplevel)
SUBMODULE_DIRS=(
	"PKGBUILD/hyprbind"
	"PKGBUILD/hyprbind-bin"
)

require_commands() {
	local cmd
	for cmd in git sed updpkgsums makepkg; do
		if ! command -v "$cmd" >/dev/null 2>&1; then
			echo "Error: required command not found: $cmd" >&2
			exit 1
		fi
	done
}

read_version() {
	local version_arg=${1:-}

	if [ -n "$version_arg" ]; then
		printf '%s\n' "$version_arg"
		return
	fi

	read -r -p "What is the new version number? (not including the 'v' prefix): " input_version
	printf '%s\n' "$input_version"
}

read_changelog() {
	local changelog_arg=${1:-}

	if [ -n "$changelog_arg" ]; then
		printf '%s\n' "$changelog_arg"
		return
	fi

	read -r -p "What is the changelog summary for this release?: " input_changelog
	printf '%s\n' "$input_changelog"
}

validate_version() {
	local version=$1
	if [[ ! $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
		echo "Error: version must match MAJOR.MINOR.PATCH (e.g. 0.2.0), got: '$version'" >&2
		exit 1
	fi
}

validate_changelog() {
	local changelog=$1
	if [[ -z "${changelog//[[:space:]]/}" ]]; then
		echo "Error: changelog cannot be empty" >&2
		exit 1
	fi
}

check_main_repo_clean() {
	pushd "$ROOT_DIR" >/dev/null

	if ! git symbolic-ref -q HEAD >/dev/null; then
		echo "Error: main repository is in detached HEAD state" >&2
		exit 1
	fi

	if ! git diff --cached --quiet; then
		echo "Error: main repository has staged changes; commit or unstage them first" >&2
		exit 1
	fi

	local exclude_args=()
	local module
	for module in "${SUBMODULE_DIRS[@]}"; do
		exclude_args+=(":!$module")
	done

	if ! git diff --quiet -- . "${exclude_args[@]}"; then
		echo "Error: main repository has unstaged changes outside PKGBUILD submodules" >&2
		exit 1
	fi

	popd >/dev/null
}

sync_submodule_master() {
	local module_path=$1

	if [ ! -e "$ROOT_DIR/$module_path/.git" ]; then
		git -C "$ROOT_DIR" submodule update --init -- "$module_path"
	fi

	if [ ! -e "$ROOT_DIR/$module_path/.git" ]; then
		echo "Error: submodule '$module_path' is not initialized or registered" >&2
		exit 1
	fi

	pushd "$ROOT_DIR/$module_path" >/dev/null

	if [ -n "$(git status --porcelain)" ]; then
		echo "Error: submodule '$module_path' has uncommitted or untracked changes" >&2
		exit 1
	fi

	git fetch origin master
	if git show-ref --verify --quiet refs/heads/master; then
		git checkout master
		git merge --ff-only origin/master
	else
		git checkout -b master origin/master
	fi

	popd >/dev/null
}

update_pkgbuild_files() {
	local module_path=$1
	local version=$2

	pushd "$ROOT_DIR/$module_path" >/dev/null
	sed -i "s|^pkgver=.*|pkgver=$version|" PKGBUILD
	sed -i "s|^pkgrel=.*|pkgrel=1|" PKGBUILD
	updpkgsums
	makepkg --printsrcinfo > .SRCINFO
	popd >/dev/null
}

commit_and_push_submodule() {
	local module_path=$1
	local version=$2
	local changelog=$3

	pushd "$ROOT_DIR/$module_path" >/dev/null
	git add -- PKGBUILD .SRCINFO

	if ! git diff --cached --quiet -- PKGBUILD .SRCINFO; then
		git commit -m "Update to version $version" -m "Changelog: $changelog" -- PKGBUILD .SRCINFO
	else
		echo "No changes to commit in $module_path"
	fi

	if [ "$(git rev-list --count origin/master..HEAD)" -gt 0 ]; then
		git push origin master
	else
		echo "Nothing to push in $module_path"
	fi

	popd >/dev/null
}

commit_and_push_main_repo() {
	local version=$1
	local changelog=$2

	pushd "$ROOT_DIR" >/dev/null
	git add -- "${SUBMODULE_DIRS[@]}"

	if ! git diff --cached --quiet -- "${SUBMODULE_DIRS[@]}"; then
		git commit -m "chore: Update PKGBUILD submodules to $version" -m "" -m "Changelog: $changelog" -- "${SUBMODULE_DIRS[@]}"
	else
		echo "No changes to commit in main repository"
	fi

	if git rev-parse --abbrev-ref --symbolic-full-name '@{u}' >/dev/null 2>&1; then
		if [ "$(git rev-list --count '@{u}..HEAD')" -gt 0 ]; then
			git push
		else
			echo "Nothing to push in main repository"
		fi
	else
		git push
	fi

	popd >/dev/null
}

main() {
	require_commands

	local version
	local changelog
	version=$(read_version "${1:-}")
	changelog=$(read_changelog "${2:-}")
	validate_version "$version"
	validate_changelog "$changelog"

	check_main_repo_clean

	local module
	for module in "${SUBMODULE_DIRS[@]}"; do
		sync_submodule_master "$module"
	done

	for module in "${SUBMODULE_DIRS[@]}"; do
		update_pkgbuild_files "$module" "$version"
	done

	for module in "${SUBMODULE_DIRS[@]}"; do
		commit_and_push_submodule "$module" "$version" "$changelog"
	done

	commit_and_push_main_repo "$version" "$changelog"
}

main "$@"
