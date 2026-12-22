mod lines;

use super::{DownloadError, DownloadProgress};
use std::process::Stdio;
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    process::Command,
    sync::mpsc::UnboundedSender,
};

pub(super) async fn run(
    command: &mut Command,
    progress: Option<&UnboundedSender<DownloadProgress>>,
) -> Result<(), DownloadError> {
    let mut child = command
        .kill_on_drop(true)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| DownloadError::Process("stdout unavailable".into()))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| DownloadError::Process("stderr unavailable".into()))?;
    let mut stdout = BufReader::new(stdout).lines();
    let mut stderr = BufReader::new(stderr).lines();
    let (mut out_open, mut err_open) = (true, true);
    let mut details = String::new();
    while out_open || err_open {
        tokio::select! {
            line = stdout.next_line(), if out_open => match line? {
                Some(line) => lines::handle(&line, progress, &mut details),
                None => out_open = false,
            },
            line = stderr.next_line(), if err_open => match line? {
                Some(line) => lines::handle(&line, progress, &mut details),
                None => err_open = false,
            },
        }
    }
    let status = child.wait().await?;
    if !status.success() {
        return Err(DownloadError::Process(format!("{status} {details}")));
    }
    Ok(())
}
