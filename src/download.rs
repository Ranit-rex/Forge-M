use anyhow::{anyhow, Context, Result};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};

#[derive(Debug)]
pub enum DownloadEvent {
    Progress { downloaded: u64, total: Option<u64> },
    Complete(PathBuf),
    Failed(String),
}

pub fn start_model_download(url: &'static str, destination: PathBuf) -> std::sync::mpsc::Receiver<DownloadEvent> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || download_to_storage(url, &destination, sender));
    receiver
}

fn download_to_storage(url: &str, destination: &Path, sender: Sender<DownloadEvent>) {
    let result = (|| -> Result<PathBuf> {
        if destination.is_file() && fs::metadata(destination)?.len() > 1024 * 1024 {
            return Ok(destination.to_path_buf());
        }
        let parent = destination.parent().context("Model storage directory is missing")?;
        fs::create_dir_all(parent).context("Could not create private model storage")?;
        let temporary = destination.with_extension("gguf.part");
        let _ = fs::remove_file(&temporary);

        let client = reqwest::blocking::Client::builder()
            .user_agent("AURA-AI/0.4")
            .build()?;
        let mut response = client.get(url).send()?.error_for_status()?;
        let total = response.content_length();
        let mut file = OpenOptions::new().create_new(true).write(true).open(&temporary)
            .context("Could not create temporary model file")?;
        let mut downloaded = 0_u64;
        let mut buffer = [0_u8; 128 * 1024];
        loop {
            let count = response.read(&mut buffer)?;
            if count == 0 { break; }
            file.write_all(&buffer[..count])?;
            downloaded += count as u64;
            if downloaded % (1024 * 1024) < buffer.len() as u64 {
                let _ = sender.send(DownloadEvent::Progress { downloaded, total });
            }
        }
        file.sync_all()?;
        drop(file);
        if downloaded < 1024 * 1024 {
            let _ = fs::remove_file(&temporary);
            return Err(anyhow!("Downloaded file is too small to be a valid GGUF model."));
        }
        if let Some(expected) = total {
            if downloaded != expected {
                let _ = fs::remove_file(&temporary);
                return Err(anyhow!("Incomplete download: received {downloaded} of {expected} bytes."));
            }
        }
        // Atomic rename means the app never treats a partial download as installed.
        if destination.exists() { fs::remove_file(destination)?; }
        fs::rename(&temporary, destination).context("Could not finalize model file")?;
        Ok(destination.to_path_buf())
    })();

    match result {
        Ok(path) => { let _ = sender.send(DownloadEvent::Complete(path)); }
        Err(error) => { let _ = sender.send(DownloadEvent::Failed(error.to_string())); }
    }
}
