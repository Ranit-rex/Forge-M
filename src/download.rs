use anyhow::{anyhow, Context, Result};
use std::ffi::CString;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};

pub struct RemoteModel {
    _file: File,
    pub path: PathBuf,
}

impl std::fmt::Debug for RemoteModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RemoteModel").field("path", &self.path).finish()
    }
}

#[derive(Debug)]
pub enum DownloadEvent {
    Progress { downloaded: u64, total: Option<u64> },
    Complete(RemoteModel),
    Failed(String),
}

impl RemoteModel {
    fn new() -> Result<Self> {
        let name = CString::new("aura-model")?;
        let fd = unsafe { libc::syscall(libc::SYS_memfd_create, name.as_ptr(), libc::MFD_CLOEXEC) };
        if fd < 0 {
            return Err(std::io::Error::last_os_error())
                .context("RAM-only model loading is not supported on this Android device");
        }
        let file = unsafe { File::from_raw_fd(fd as i32) };
        let path = PathBuf::from(format!("/proc/self/fd/{}", file.as_raw_fd()));
        Ok(Self { _file: file, path })
    }
}

pub fn start_model_stream(url: &'static str) -> std::sync::mpsc::Receiver<DownloadEvent> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || stream_to_ram(url, sender));
    receiver
}

fn available_memory_bytes() -> Option<u64> {
    let meminfo = std::fs::read_to_string("/proc/meminfo").ok()?;
    let line = meminfo.lines().find(|line| line.starts_with("MemAvailable:"))?;
    let kb = line.split_whitespace().nth(1)?.parse::<u64>().ok()?;
    Some(kb.saturating_mul(1024))
}

fn stream_to_ram(url: &str, sender: Sender<DownloadEvent>) {
    let result = (|| -> Result<RemoteModel> {
        let client = reqwest::blocking::Client::builder()
            .user_agent("AURA-AI/0.3")
            .build()?;
        let mut response = client.get(url).send()?.error_for_status()?;
        let total = response.content_length();

        if let (Some(size), Some(available)) = (total, available_memory_bytes()) {
            let required = size.saturating_mul(13) / 10 + 256 * 1024 * 1024;
            if available < required {
                return Err(anyhow!(
                    "Not enough free RAM. About {} MB is required; {} MB is available.",
                    required / (1024 * 1024),
                    available / (1024 * 1024)
                ));
            }
        }

        let mut model = RemoteModel::new()?;
        let mut downloaded = 0_u64;
        let mut buffer = [0_u8; 128 * 1024];
        loop {
            let count = response.read(&mut buffer)?;
            if count == 0 { break; }
            model._file.write_all(&buffer[..count])?;
            downloaded += count as u64;
            if downloaded % (1024 * 1024) < buffer.len() as u64 {
                let _ = sender.send(DownloadEvent::Progress { downloaded, total });
            }
        }
        if let Some(expected) = total {
            if downloaded != expected {
                return Err(anyhow!("Incomplete model stream: received {downloaded} of {expected} bytes."));
            }
        }
        model._file.sync_all()?;
        model._file.seek(SeekFrom::Start(0))?;
        Ok(model)
    })();

    match result {
        Ok(model) => { let _ = sender.send(DownloadEvent::Complete(model)); }
        Err(error) => { let _ = sender.send(DownloadEvent::Failed(error.to_string())); }
    }
}
