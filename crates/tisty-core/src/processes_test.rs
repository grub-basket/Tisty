use super::*;

fn shell(bash_script: &str, powershell_script: &str) -> Option<Command> {
    if let Some(bash) = crate::platform::bash() {
        let mut command = Command::new(bash);
        command.arg("-c").arg(bash_script);
        return Some(command);
    }
    let powershell = crate::platform::powershell()?;
    let mut command = Command::new(powershell);
    command.args(crate::platform::POWERSHELL_ARGS);
    command.arg("-Command").arg(powershell_script);
    Some(command)
}

fn started(command: Command, heard: &[u8], timeout: Duration) -> Started {
    Started {
        command,
        heard: heard.to_vec(),
        timeout,
        asked_at: Instant::now(),
    }
}

#[test]
fn an_exit_code_and_trimmed_stderr_come_back() {
    let Some(command) = shell(
        "printf '  oops  \\n' >&2; exit 3",
        "[Console]::Error.Write('  oops  '); exit 3",
    ) else {
        return;
    };
    let ran = run(started(command, b"", Duration::from_secs(30))).unwrap();
    assert_eq!(ran.code, Some(3));
    assert_eq!(ran.said, "oops");
    assert!(!ran.timed_out);
}

#[test]
fn stdin_reaches_the_command() {
    let Some(command) = shell(
        "cat >&2",
        "[Console]::Error.Write([Console]::In.ReadToEnd())",
    ) else {
        return;
    };
    let ran = run(started(command, b"heard this", Duration::from_secs(30))).unwrap();
    assert_eq!(ran.said, "heard this");
    assert_eq!(ran.code, Some(0));
}

#[test]
fn stderr_is_capped_at_the_most_it_keeps() {
    let Some(command) = shell(
        "head -c 200000 /dev/zero | tr '\\0' 'a' >&2",
        "[Console]::Error.Write('a' * 200000)",
    ) else {
        return;
    };
    let ran = run(started(command, b"", Duration::from_secs(30))).unwrap();
    assert_eq!(ran.said.len(), SAID_AT_MOST);
    assert!(ran.said.bytes().all(|one| one == b'a'));
}

#[test]
fn a_command_past_its_timeout_is_cut() {
    let Some(command) = shell("sleep 30", "Start-Sleep -Seconds 30") else {
        return;
    };
    let timeout = Duration::from_millis(400);
    let ran = run(started(command, b"", timeout)).unwrap();
    assert!(ran.timed_out);
    assert_eq!(ran.code, None);
    assert!(ran.took >= timeout);
    assert!(ran.took < Duration::from_secs(10));
}

#[test]
fn the_deadline_counts_from_when_it_was_asked() {
    let Some(command) = shell("sleep 30", "Start-Sleep -Seconds 30") else {
        return;
    };
    let ran = run(Started {
        command,
        heard: Vec::new(),
        timeout: Duration::from_secs(5),
        asked_at: Instant::now() - Duration::from_secs(60),
    })
    .unwrap();
    assert!(ran.timed_out);
    assert_eq!(ran.code, None);
    assert!(ran.took < Duration::from_secs(4));
}

#[test]
fn a_missing_program_is_an_error() {
    let command = Command::new("tisty-no-such-program-anywhere");
    assert!(run(started(command, b"", Duration::from_secs(5))).is_err());
}
