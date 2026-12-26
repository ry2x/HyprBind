#!/usr/bin/env bash

set -euo pipefail

ROOT_DIR=$(git rev-parse --show-toplevel)
SUBMODULE_DIRS=(
	"PKGBUILD/hyprbind"
	"PKGBUILD/hyprbind-bin"
)
SRCDEST_DIR=""

cleanup() {
	if [ -n "$SRCDEST_DIR" ] && [ -d "$SRCDEST_DIR" ]; then
		rm -rf "$SRCDEST_DIR"
	fi
}

trap cleanup EXIT

require_commands() {
	local cmd
	for cmd in git sed updpkgsums makepkg mktemp; do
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

is_allowed_retry_commit() {
	local match_mode=$1
	local base_ref=$2
	local expected_subject=$3
	shift 3
	local allowed_paths=("$@")

	local ahead
	ahead=$(git rev-list --count "${base_ref}..HEAD")
	if [ "$ahead" -eq 0 ]; then
		return 0
	fi

	if [ "$ahead" -ne 1 ]; then
		return 1
	fi

	local subject
	subject=$(git log -1 --format='%s' HEAD)
	if [ "$subject" != "$expected_subject" ]; then
		return 1
	fi

	local changed_files=()
	mapfile -t changed_files < <(git diff-tree --no-commit-id --name-only -r HEAD)
	if [ "${#changed_files[@]}" -eq 0 ]; then
		return 1
	fi

	if [ "$match_mode" = "exact" ] && [ "${#changed_files[@]}" -ne "${#allowed_paths[@]}" ]; then
		return 1
	fi

	local file allowed matched
	for file in "${changed_files[@]}"; do
		matched=false
		for allowed in "${allowed_paths[@]}"; do
			if [ "$file" = "$allowed" ]; then
				matched=true
				break
			fi
		done
		if [ "$matched" = false ]; then
			return 1
		fi
	done

	return 0
}

resolve_main_upstream() {
	local branch remote merge_ref

	branch=$(git symbolic-ref --short -q HEAD) || {
		echo "Error: main repository is in detached HEAD state" >&2
		exit 1
	}

	if ! git rev-parse --abbrev-ref --symbolic-full-name '@{u}' >/dev/null 2>&1; then
		echo "Error: main repository branch '$branch' has no upstream tracking branch configured" >&2
		exit 1
	fi

	remote=$(git config --get "branch.${branch}.remote" || true)
	merge_ref=$(git config --get "branch.${branch}.merge" || true)
	if [ -z "$remote" ] || [ -z "$merge_ref" ]; then
		echo "Error: cannot resolve upstream remote/ref for branch '$branch'" >&2
		exit 1
	fi

	printf '%s\t%s\n' "$remote" "$merge_ref"
}

check_main_repo_clean() {
	local version=$1

	pushd "$ROOT_DIR" >/dev/null

	resolve_main_upstream >/dev/null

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

	# Main repo commit may legitimately update 1 or all tracked submodules if one was already up to date.
	local expected_subject="chore: Update PKGBUILD submodules to $version"
	if ! is_allowed_retry_commit subset '@{u}' "$expected_subject" "${SUBMODULE_DIRS[@]}"; then
		echo "Error: main repository has unrelated unpushed commits ahead of upstream" >&2
		exit 1
	fi

	popd >/dev/null
}

sync_submodule_master() {
	local module_path=$1
	local version=$2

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

	local expected_subject="Update to version $version"
	if ! is_allowed_retry_commit exact 'origin/master' "$expected_subject" PKGBUILD .SRCINFO; then
		echo "Error: submodule '$module_path' has unrelated unpushed commits ahead of origin/master" >&2
		exit 1
	fi

	popd >/dev/null
}

update_pkgbuild_files() {
	local module_path=$1
	local version=$2

	pushd "$ROOT_DIR/$module_path" >/dev/null
	sed -i "s|^pkgver=.*|pkgver=$version|" PKGBUILD
	sed -i "s|^pkgrel=.*|pkgrel=1|" PKGBUILD
	SRCDEST="$SRCDEST_DIR" updpkgsums
	SRCDEST="$SRCDEST_DIR" makepkg --printsrcinfo > .SRCINFO
	popd >/dev/null
}

commit_submodule() {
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

	popd >/dev/null
}

push_submodule() {
	local module_path=$1
	local version=$2

	pushd "$ROOT_DIR/$module_path" >/dev/null

	local ahead
	ahead=$(git rev-list --count origin/master..HEAD)
	if [ "$ahead" -eq 0 ]; then
		echo "Nothing to push in $module_path"
		popd >/dev/null
		return
	fi

	local expected_subject="Update to version $version"
	if ! is_allowed_retry_commit exact 'origin/master' "$expected_subject" PKGBUILD .SRCINFO; then
		echo "Error: refusing to push unexpected commits in $module_path" >&2
		exit 1
	fi

	git push origin HEAD:refs/heads/master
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

	local ahead
	ahead=$(git rev-list --count '@{u}..HEAD')
	if [ "$ahead" -eq 0 ]; then
		echo "Nothing to push in main repository"
		popd >/dev/null
		return
	fi

	local expected_subject="chore: Update PKGBUILD submodules to $version"
	if ! is_allowed_retry_commit subset '@{u}' "$expected_subject" "${SUBMODULE_DIRS[@]}"; then
		echo "Error: refusing to push unexpected commits in main repository" >&2
		exit 1
	fi

	local remote merge_ref
	IFS=$'\t' read -r remote merge_ref < <(resolve_main_upstream)
	git push "$remote" "HEAD:${merge_ref}"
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

	check_main_repo_clean "$version"

	SRCDEST_DIR=$(mktemp -d)

	local module
	for module in "${SUBMODULE_DIRS[@]}"; do
		sync_submodule_master "$module" "$version"
	done

	for module in "${SUBMODULE_DIRS[@]}"; do
		update_pkgbuild_files "$module" "$version"
	done

	for module in "${SUBMODULE_DIRS[@]}"; do
		commit_submodule "$module" "$version" "$changelog"
	done

	for module in "${SUBMODULE_DIRS[@]}"; do
		push_submodule "$module" "$version"
	done

	commit_and_push_main_repo "$version" "$changelog"
}

main "$@"
