use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::mpsc::Sender;

#[derive(Debug)]
pub enum DownloadEvent {
    Progress { downloaded: u64, total: Option<u64> },
    Complete(PathBuf),
    Failed(String),
}

pub fn start_model_download(
    url: &'static str,
    expected_sha256: &'static str,
    destination: PathBuf,
) -> std::sync::mpsc::Receiver<DownloadEvent> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || download(url, expected_sha256, destination, sender));
    receiver
}

fn download(
    url: &str,
    expected_sha256: &str,
    destination: PathBuf,
    sender: Sender<DownloadEvent>,
) {
    let result = (|| -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }

        let temporary = destination.with_extension("gguf.part");
        let mut response = reqwest::blocking::Client::builder()
            .user_agent("AURA-AI/0.2")
            .build()?
            .get(url)
            .send()?
            .error_for_status()?;

        let total = response.content_length();
        let mut output = File::create(&temporary)?;
        let mut hasher = Sha256::new();
        let mut downloaded = 0_u64;
        let mut buffer = [0_u8; 128 * 1024];

        loop {
            let count = response.read(&mut buffer)?;
            if count == 0 { break; }
            output.write_all(&buffer[..count])?;
            hasher.update(&buffer[..count]);
            downloaded += count as u64;

            if downloaded % (1024 * 1024) < buffer.len() as u64 {
                let _ = sender.send(DownloadEvent::Progress { downloaded, total });
            }
        }

        output.sync_all()?;
        let actual_sha256 = format!("{:x}", hasher.finalize());
        if actual_sha256 != expected_sha256 {
            let _ = fs::remove_file(&temporary);
            return Err(format!(
                "Model integrity check failed. Expected {expected_sha256}, received {actual_sha256}."
            ).into());
        }

        if destination.exists() { fs::remove_file(&destination)?; }
        fs::rename(&temporary, &destination)?;
        let _ = sender.send(DownloadEvent::Complete(destination));
        Ok(())
    })();

    if let Err(error) = result {
        let _ = sender.send(DownloadEvent::Failed(error.to_string()));
    }
}
