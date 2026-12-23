use std::{
    io,
    process::{Command, Output},
};

fn decode_output(args: &[&str], output: Output) -> io::Result<String> {
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "hyprctl {} ({}): {}",
            args.join(" "),
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    String::from_utf8(output.stdout).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

fn hyprctl(args: &[&str]) -> io::Result<String> {
    let output = Command::new("hyprctl")
        .args(args)
        .output()
        .map_err(|e| io::Error::new(e.kind(), format!("hyprctl {}: {e}", args.join(" "))))?;
    decode_output(args, output)
}

pub fn fetch_hyprctl_binds() -> io::Result<String> {
    hyprctl(&["-j", "binds"])
}

pub fn fetch_submap() -> io::Result<String> {
    hyprctl(&["submap"])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;

    #[test]
    fn failed_command_reports_status_and_stderr() {
        let output = Output {
            status: ExitStatus::from_raw(3 << 8),
            stdout: vec![],
            stderr: b"no compositor\n".to_vec(),
        };
        let error = decode_output(&["-j", "binds"], output)
            .expect_err("command failed")
            .to_string();
        assert!(error.contains("hyprctl -j binds"));
        assert!(error.contains("exit status: 3"));
        assert!(error.ends_with("no compositor"));
    }
}
