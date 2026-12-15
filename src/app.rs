use crate::download::{self, DownloadEvent};
use crate::inference::{self, InferenceEvent};
use crate::models::{ModelId, MODELS};
use eframe::egui;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use std::fs;
use std::sync::mpsc::{Receiver, Sender};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab { Chat, Models, Settings }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Role { User, Assistant }

#[derive(Serialize, Deserialize)]
struct ChatMessage { role: Role, content: String }

pub struct AuraApp {
    models_dir: PathBuf,
    history_path: PathBuf,
    tab: Tab,
    chat_input: String,
    chat_history: Vec<ChatMessage>,
    download_rx: Option<Receiver<DownloadEvent>>,
    download_progress: Option<(u64, Option<u64>)>,
    download_busy: bool,
    inference_tx: Option<Sender<String>>,
    inference_rx: Option<Receiver<InferenceEvent>>,
    inference_ready: bool,
    inference_loading: bool,
    inference_busy: bool,
    status: String,
}

impl AuraApp {
    pub fn new(data_dir: PathBuf) -> Self {
        let models_dir = data_dir.join("models");
        let model_path = models_dir.join("Qwen2.5-1.5B-Instruct-Q4_K_M.gguf");
        let history_path = data_dir.join("chat_history.json");
        let chat_history = fs::read(&history_path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Vec<ChatMessage>>(&bytes).ok())
            .unwrap_or_default();
        let mut app = Self {
            models_dir,
            history_path,
            tab: Tab::Chat,
            chat_input: String::new(),
            chat_history,
            download_rx: None,
            download_progress: None,
            download_busy: false,
            inference_tx: None,
            inference_rx: None,
            inference_ready: false,
            inference_loading: false,
            inference_busy: false,
            status: "Choose a model to begin.".to_owned(),
        };
        if model_path.is_file() { app.start_inference(model_path); }
        app
    }

    fn apply_theme(ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::from_rgb(0, 0, 0);
        visuals.window_fill = egui::Color32::from_rgb(24, 24, 24);
        visuals.extreme_bg_color = egui::Color32::from_rgb(0, 0, 0);
        visuals.faint_bg_color = egui::Color32::from_rgb(31, 31, 31);
        visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(31, 31, 31);
        visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(39, 39, 39);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(49, 49, 49);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(66, 103, 139);
        visuals.selection.bg_fill = egui::Color32::from_rgb(66, 116, 158);
        visuals.widgets.noninteractive.fg_stroke.color = egui::Color32::from_rgb(235, 238, 243);
        visuals.widgets.inactive.fg_stroke.color = egui::Color32::from_rgb(235, 238, 243);
        visuals.widgets.hovered.fg_stroke.color = egui::Color32::WHITE;
        visuals.widgets.active.fg_stroke.color = egui::Color32::WHITE;
        ctx.set_visuals(visuals);
    }

    fn poll_background_tasks(&mut self, ctx: &egui::Context) {
        if let Some(receiver) = self.download_rx.take() {
            let mut keep_receiver = true;
            while let Ok(event) = receiver.try_recv() {
                match event {
                    DownloadEvent::Progress { downloaded, total } => {
                        self.download_progress = Some((downloaded, total));
                    }
                    DownloadEvent::Complete(path) => {
                        self.download_busy = false;
                        self.download_progress = None;
                        self.status = "Model installed. Loading the local AI engine…".to_owned();
                        self.start_inference(path);
                        keep_receiver = false;
                        break;
                    }
                    DownloadEvent::Failed(error) => {
                        self.download_busy = false;
                        self.download_progress = None;
                        self.status = format!("Download failed: {error}");
                        keep_receiver = false;
                        break;
                    }
                }
            }
            if keep_receiver { self.download_rx = Some(receiver); }
        }

        if let Some(receiver) = self.inference_rx.take() {
            while let Ok(event) = receiver.try_recv() {
                match event {
                    InferenceEvent::Ready => {
                        self.inference_ready = true;
                        self.inference_loading = false;
                        self.status = "Qwen is ready. Chat works offline.".to_owned();
                    }
                    InferenceEvent::Response(response) => {
                        self.chat_history.push(ChatMessage { role: Role::Assistant, content: response });
                        self.save_history();
                        self.inference_busy = false;
                    }
                    InferenceEvent::Failed(error) => {
                        self.status = error;
                        self.inference_ready = false;
                        self.inference_loading = false;
                        self.inference_busy = false;
                    }
                }
            }
            self.inference_rx = Some(receiver);
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(120));
    }

    fn start_inference(&mut self, model_path: PathBuf) {
        if !model_path.is_file() { return; }
        let (sender, receiver) = inference::start_worker(model_path);
        self.inference_tx = Some(sender);
        self.inference_rx = Some(receiver);
        self.inference_loading = true;
        self.status = "Loading Qwen into phone memory…".to_owned();
    }

    fn start_qwen_download(&mut self) {
        let model = MODELS[0];
        let (Some(url), Some(hash), Some(filename)) = (model.download_url, model.sha256, model.filename) else { return; };
        let destination = self.models_dir.join(filename);
        if destination.is_file() {
            self.start_inference(destination);
            return;
        }
        self.download_rx = Some(download::start_model_download(url, hash, destination));
        self.download_busy = true;
        self.download_progress = Some((0, None));
        self.status = "Downloading Qwen. Keep the app open until it finishes.".to_owned();
    }

    fn save_history(&self) {
        if let Ok(bytes) = serde_json::to_vec(&self.chat_history) {
            let temporary = self.history_path.with_extension("json.tmp");
            if fs::write(&temporary, bytes).is_ok() {
                let _ = fs::rename(temporary, &self.history_path);
            }
        }
    }

    fn send_prompt(&mut self) {
        let prompt = self.chat_input.trim().to_owned();
        if prompt.is_empty() || self.inference_busy || !self.inference_ready { return; }
        let transcript = self.chat_history.iter().rev().take(8).collect::<Vec<_>>()
            .into_iter().rev()
            .map(|message| {
                let speaker = if message.role == Role::User { "User" } else { "AURA AI" };
                format!("{speaker}: {}", message.content)
            })
            .collect::<Vec<_>>()
            .join("\n");
        let transcript = transcript.chars()
            .skip(transcript.chars().count().saturating_sub(4000))
            .collect::<String>();
        let contextual_prompt = if transcript.is_empty() {
            prompt.clone()
        } else {
            format!("Continue this conversation using the context below.\n{transcript}\nUser: {prompt}")
        };
        if let Some(sender) = &self.inference_tx {
            if sender.send(contextual_prompt).is_ok() {
                self.chat_history.push(ChatMessage { role: Role::User, content: prompt });
                self.save_history();
                self.chat_input.clear();
                self.inference_busy = true;
            } else {
                self.status = "AI worker stopped. Restart the app to reload the model.".to_owned();
            }
        }
    }

    fn header(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("AURA").size(24.0).strong().color(egui::Color32::WHITE));
            ui.label(egui::RichText::new("AI").size(24.0).strong().color(egui::Color32::from_rgb(133, 174, 205)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (label, color) = if self.inference_ready {
                    ("LOCAL AI READY", egui::Color32::from_rgb(139, 190, 155))
                } else if self.download_busy {
                    ("DOWNLOADING MODEL", egui::Color32::from_rgb(224, 190, 120))
                } else {
                    ("ON DEVICE", egui::Color32::from_rgb(150, 165, 181))
                };
                ui.label(egui::RichText::new(label).size(9.0).strong().color(color));
            });
        });
    }

    fn navigation(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for (tab, label) in [(Tab::Chat, "Chat"), (Tab::Models, "Models"), (Tab::Settings, "Settings")] {
                if ui.selectable_label(self.tab == tab, egui::RichText::new(label).size(14.0).strong()).clicked() {
                    self.tab = tab;
                }
            }
        });
    }

    fn chat_screen(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        if self.chat_history.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(34.0);
                ui.label(egui::RichText::new("Your AI. Your phone.").size(25.0).strong());
                ui.add_space(6.0);
                ui.label(egui::RichText::new("Private AI conversations, right on your device.").size(12.0).color(egui::Color32::from_rgb(170, 178, 190)));
                ui.add_space(26.0);
            });
            egui::Frame::group(ui.style())
                .fill(egui::Color32::from_rgb(24, 24, 24))
                .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(58, 64, 74)))
                .corner_radius(egui::CornerRadius::same(16))
                .inner_margin(egui::Margin::same(18))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(if self.inference_ready { "Qwen is ready" } else { "Start with your first model" }).size(16.0).strong());
                    ui.add_space(5.0);
                    ui.label(egui::RichText::new(if self.inference_ready { "Ask a question below to start chatting." } else { "Download the recommended model once. After that, chat without internet." }).size(12.0).color(egui::Color32::from_rgb(170, 178, 190)));
                    ui.add_space(12.0);
                    if !self.inference_ready && ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Explore models")).clicked() {
                        self.tab = Tab::Models;
                    }
                });
        } else {
            egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                for message in &self.chat_history {
                    let is_user = message.role == Role::User;
                    let fill = if is_user { egui::Color32::from_rgb(37, 55, 72) } else { egui::Color32::from_rgb(24, 24, 24) };
                    egui::Frame::group(ui.style())
                        .fill(fill)
                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(54, 61, 72)))
                        .corner_radius(egui::CornerRadius::same(14))
                        .inner_margin(egui::Margin::same(12))
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new(if is_user { "YOU" } else { "AURA AI" }).size(9.0).strong().color(egui::Color32::from_rgb(157, 184, 208)));
                            ui.add_space(4.0);
                            ui.label(egui::RichText::new(&message.content).size(14.0));
                        });
                    ui.add_space(8.0);
                }
                if self.inference_busy {
                    ui.label(egui::RichText::new("AURA is thinking…").size(12.0).color(egui::Color32::from_rgb(170, 178, 190)));
                }
            });
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let enabled = self.inference_ready && !self.inference_busy;
            let response = ui.add_enabled(
                enabled,
                egui::TextEdit::singleline(&mut self.chat_input)
                    .hint_text(if self.inference_ready { "Message AURA AI…" } else { "Install a model to start chatting…" })
                    .desired_width(f32::INFINITY),
            );
            let send_clicked = ui.add_enabled(enabled, egui::Button::new("Send")).clicked();
            if enabled && response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                self.send_prompt();
            } else if send_clicked {
                self.send_prompt();
            }
        });
    }

    fn models_screen(&mut self, ui: &mut egui::Ui) {
        ui.heading("AI models");
        ui.label(egui::RichText::new("Choose a model to download to this phone.").size(12.0).color(egui::Color32::from_rgb(170, 178, 190)));
        ui.add_space(14.0);

        for model in MODELS {
            let is_qwen = model.id == ModelId::Qwen15B;
            egui::Frame::group(ui.style())
                .fill(egui::Color32::from_rgb(24, 24, 24))
                .stroke(egui::Stroke::new(1.0, if model.recommended { egui::Color32::from_rgb(80, 116, 145) } else { egui::Color32::from_rgb(58, 64, 74) }))
                .corner_radius(egui::CornerRadius::same(14))
                .inner_margin(egui::Margin::same(14))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new(model.name).size(15.0).strong());
                            ui.label(egui::RichText::new(model.family).size(10.0).color(egui::Color32::from_rgb(151, 177, 201)));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if model.recommended {
                                ui.label(egui::RichText::new("RECOMMENDED").size(9.0).strong().color(egui::Color32::from_rgb(139, 190, 155)));
                            }
                        });
                    });
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new(model.description).size(11.0).color(egui::Color32::from_rgb(180, 187, 198)));
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new(model.size).size(10.0).color(egui::Color32::from_rgb(151, 177, 201)));
                    ui.add_space(8.0);
                    if is_qwen {
                        let button_label = if self.inference_ready { "Installed · Ready" } else if self.inference_loading { "Loading model…" } else if self.download_busy { "Downloading…" } else { "Download model" };
                        if ui.add_enabled(!self.download_busy && !self.inference_loading && !self.inference_ready, egui::Button::new(button_label)).clicked() {
                            self.start_qwen_download();
                        }
                        if self.download_busy {
                            if let Some((downloaded, total)) = self.download_progress {
                                if let Some(total) = total.filter(|value| *value > 0) {
                                    ui.add(egui::ProgressBar::new(downloaded as f32 / total as f32).show_percentage());
                                }
                                let downloaded_mb = downloaded / (1024 * 1024);
                                let total_text = total.map(|value| format!(" / {} MB", value / (1024 * 1024))).unwrap_or_default();
                                ui.label(egui::RichText::new(format!("{downloaded_mb} MB{total_text}")).size(10.0).color(egui::Color32::from_rgb(170, 178, 190)));
                            }
                        }
                    } else {
                        ui.add_enabled(false, egui::Button::new("Coming soon"));
                    }
                });
            ui.add_space(10.0);
        }
    }

    fn settings_screen(&mut self, ui: &mut egui::Ui) {
        ui.heading("Privacy and settings");
        ui.add_space(12.0);
        setting_row(ui, "AI inference", "On this device");
        setting_row(ui, "Account", "Not required");
        setting_row(ui, "Cloud AI APIs", "Not used");
        setting_row(ui, "Model storage", "Private app storage");
        setting_row(ui, "Selected model", "Qwen 2.5 1.5B");
        ui.add_space(14.0);
        ui.label(egui::RichText::new("Your prompts are processed locally. Internet is used only when you choose to download a model or update the app.").size(12.0).color(egui::Color32::from_rgb(170, 178, 190)));
    }
}

fn setting_row(ui: &mut egui::Ui, title: &str, value: &str) {
    egui::Frame::group(ui.style())
        .fill(egui::Color32::from_rgb(24, 24, 24))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(title).size(12.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(value).size(11.0).color(egui::Color32::from_rgb(170, 178, 190)));
                });
            });
        });
    ui.add_space(6.0);
}

impl eframe::App for AuraApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        Self::apply_theme(ctx);
        self.poll_background_tasks(ctx);

        egui::TopBottomPanel::top("top_bar")
            .frame(egui::Frame::new().fill(egui::Color32::BLACK).inner_margin(egui::Margin::symmetric(18, 14)))
            .show(ctx, |ui| self.header(ui));

        egui::TopBottomPanel::bottom("navigation")
            .frame(egui::Frame::new().fill(egui::Color32::BLACK).inner_margin(egui::Margin::symmetric(18, 12)))
            .show(ctx, |ui| self.navigation(ui));

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(egui::Color32::BLACK).inner_margin(egui::Margin::symmetric(18, 12)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    match self.tab {
                        Tab::Chat => self.chat_screen(ui),
                        Tab::Models => self.models_screen(ui),
                        Tab::Settings => self.settings_screen(ui),
                    }
                });
                if !self.status.is_empty() {
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new(&self.status).size(10.0).color(egui::Color32::from_rgb(151, 177, 201)));
                }
            });
    }
}
