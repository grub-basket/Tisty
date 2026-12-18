use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use tisty_platform::{Current, Processes};

pub(crate) const SAID_AT_MOST: usize = 64 * 1024;
pub(crate) const POLL: Duration = Duration::from_millis(20);
const SAID_AFTER: Duration = Duration::from_secs(1);
pub const AFTER_END: Duration = Duration::from_millis(800);
const FELL_WITHIN: Duration = Duration::from_millis(700);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ran {
    pub code: Option<i32>,
    pub said: String,
    pub timed_out: bool,
    pub took: Duration,
}

pub struct Started {
    pub command: Command,
    pub heard: Vec<u8>,
    pub timeout: Duration,
    pub asked_at: Instant,
}

pub fn run(started: Started) -> std::io::Result<Ran> {
    let Started {
        mut command,
        heard,
        timeout,
        asked_at,
    } = started;
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    Current.alone(&mut command);
    let began = Instant::now();
    let mut child = command.spawn()?;
    if let Some(mut into) = child.stdin.take() {
        std::thread::spawn(move || {
            let _ = into.write_all(&heard);
        });
    }
    let kept = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let (tell, ended) = std::sync::mpsc::channel::<()>();
    if let Some(from) = child.stderr.take() {
        let into = std::sync::Arc::clone(&kept);
        std::thread::spawn(move || {
            let mut from = from.take(SAID_AT_MOST as u64);
            let mut chunk = [0u8; 4096];
            while let Ok(read @ 1..) = from.read(&mut chunk) {
                if let Ok(mut said) = into.lock() {
                    said.extend_from_slice(&chunk[..read]);
                }
            }
            let _ = tell.send(());
        });
    }
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            // Whoever reads its output waits for every holder of the pipe, so the tree must end before the answer.
            Ok(None) if asked_at.elapsed() >= timeout => {
                timed_out = true;
                let (felled, done) = std::sync::mpsc::channel::<()>();
                std::thread::spawn(move || {
                    let mut child = child;
                    Current.felled(&mut child);
                    let _ = felled.send(());
                });
                let _ = done.recv_timeout(FELL_WITHIN);
                break None;
            }
            Ok(None) => std::thread::sleep(POLL),
            Err(_) => break None,
        }
    };
    if !timed_out {
        let left = timeout.saturating_sub(asked_at.elapsed()) + AFTER_END;
        let _ = ended.recv_timeout(SAID_AFTER.min(left));
    }
    let said = kept.lock().map(|said| said.clone()).unwrap_or_default();
    Ok(Ran {
        code: status.and_then(|it| it.code()),
        said: String::from_utf8_lossy(&said).trim().to_string(),
        timed_out,
        took: began.elapsed(),
    })
}

#[cfg(test)]
#[path = "processes_test.rs"]
mod tests;
