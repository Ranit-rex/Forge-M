use crate::download::{self, DownloadEvent};
use crate::inference::{self, InferenceEvent, InferenceRequest};
use crate::models::{ModelId, MODELS};
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Chat,
    Models,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Role {
    User,
    Assistant,
}

#[derive(Serialize, Deserialize)]
struct ChatMessage {
    role: Role,
    content: String,
}

pub struct AuraApp {
    history_path: PathBuf,
    model_path: PathBuf,
    tab: Tab,
    chat_input: String,
    chat_history: Vec<ChatMessage>,
    code_mode: bool,
    download_rx: Option<Receiver<DownloadEvent>>,
    download_progress: Option<(u64, Option<u64>)>,
    download_busy: bool,
    inference_tx: Option<Sender<InferenceRequest>>,
    inference_rx: Option<Receiver<InferenceEvent>>,
    inference_ready: bool,
    inference_loading: bool,
    inference_busy: bool,
    status: String,
}

impl AuraApp {
    pub fn new(data_dir: PathBuf) -> Self {
        let model_dir = data_dir.join("models");
        let _ = fs::create_dir_all(&model_dir);
        let model_path = model_dir.join("qwen-0.5b-q4km.gguf");
        let history_path = data_dir.join("chat_history.json");
        let chat_history = fs::read(&history_path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Vec<ChatMessage>>(&bytes).ok())
            .unwrap_or_default();

        let mut app = Self {
            history_path,
            model_path,
            tab: Tab::Chat,
            chat_input: String::new(),
            chat_history,
            code_mode: false,
            download_rx: None,
            download_progress: None,
            download_busy: false,
            inference_tx: None,
            inference_rx: None,
            inference_ready: false,
            inference_loading: false,
            inference_busy: false,
            status: "Choose a model. Downloaded models stay saved on this phone.".to_owned(),
        };

        app
    }

    fn apply_theme(ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::BLACK;
        visuals.window_fill = egui::Color32::from_rgb(24, 24, 24);
        visuals.extreme_bg_color = egui::Color32::BLACK;
        visuals.faint_bg_color = egui::Color32::from_rgb(31, 31, 31);
        visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(24, 24, 24);
        visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(39, 39, 39);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(49, 49, 49);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(66, 103, 139);
        visuals.selection.bg_fill = egui::Color32::from_rgb(66, 116, 158);
        visuals.widgets.noninteractive.fg_stroke.color = egui::Color32::from_rgb(235, 238, 243);
        visuals.widgets.inactive.fg_stroke.color = egui::Color32::from_rgb(235, 238, 243);
        visuals.widgets.hovered.fg_stroke.color = egui::Color32::WHITE;
        visuals.widgets.active.fg_stroke.color = egui::Color32::WHITE;
        visuals.override_text_color = Some(egui::Color32::from_rgb(235, 238, 243));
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
                        self.status = "Model saved on this phone. Loading the local AI engine…".to_owned();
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
            if keep_receiver {
                self.download_rx = Some(receiver);
            }
        }

        if let Some(receiver) = self.inference_rx.take() {
            while let Ok(event) = receiver.try_recv() {
                match event {
                    InferenceEvent::Ready => {
                        self.inference_ready = true;
                        self.inference_loading = false;
                        self.status = "Qwen is ready. Prompts run locally on this phone.".to_owned();
                    }
                    InferenceEvent::Response(response) => {
                        self.chat_history.push(ChatMessage {
                            role: Role::Assistant,
                            content: response,
                        });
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
        let (sender, receiver) = inference::start_worker(model_path);
        self.inference_tx = Some(sender);
        self.inference_rx = Some(receiver);
        self.inference_loading = true;
        self.status = "Loading saved Qwen model…".to_owned();
    }

    fn start_qwen_download(&mut self) {
        if self.model_path.is_file() {
            self.start_inference(self.model_path.clone());
            return;
        }
        let model = MODELS[0];
        let Some(url) = model.download_url else { return; };
        self.download_rx = Some(download::start_model_download(url, self.model_path.clone()));
        self.download_busy = true;
        self.download_progress = Some((0, None));
        self.status = "Downloading model to private app storage. Keep AURA open until it finishes.".to_owned();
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
        if prompt.is_empty() || self.inference_busy || !self.inference_ready {
            return;
        }

        let transcript = self
            .chat_history
            .iter()
            .rev()
            .take(8)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(|message| {
                let speaker = if message.role == Role::User {
                    "User"
                } else {
                    "AURA AI"
                };
                format!("{speaker}: {}", message.content)
            })
            .collect::<Vec<_>>()
            .join("\n");
        let transcript = transcript
            .chars()
            .skip(transcript.chars().count().saturating_sub(4000))
            .collect::<String>();
        let contextual_prompt = if transcript.is_empty() {
            prompt.clone()
        } else {
            format!(
                "Continue this conversation using the context below.\n{transcript}\nUser: {prompt}"
            )
        };

        if let Some(sender) = &self.inference_tx {
            let request = InferenceRequest {
                prompt: contextual_prompt,
                code_mode: self.code_mode,
            };
            if sender.send(request).is_ok() {
                self.chat_history.push(ChatMessage {
                    role: Role::User,
                    content: prompt,
                });
                self.save_history();
                self.chat_input.clear();
                self.inference_busy = true;
            } else {
                self.status =
                    "AI worker stopped. Restart the app to reload the model.".to_owned();
            }
        }
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("AURA AI")
                    .size(19.0)
                    .strong()
                    .color(egui::Color32::WHITE),
            );
            ui.add_space(10.0);
            for (tab, label) in [
                (Tab::Chat, "Chat"),
                (Tab::Models, "Models"),
                (Tab::Settings, "Settings"),
            ] {
                let selected = self.tab == tab;
                if ui
                    .selectable_label(
                        selected,
                        egui::RichText::new(label).size(12.0).strong(),
                    )
                    .clicked()
                {
                    self.tab = tab;
                }
            }
            if self.tab == Tab::Chat && ui.button(egui::RichText::new("＋ New").size(11.0)).clicked() {
                self.chat_history.clear();
                self.save_history();
                self.chat_input.clear();
            }
            ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    let (label, color) = if self.inference_ready {
                        ("READY", egui::Color32::from_rgb(139, 190, 155))
                    } else if self.download_busy {
                        ("DOWNLOADING", egui::Color32::from_rgb(224, 190, 120))
                    } else if self.inference_loading {
                        ("LOADING", egui::Color32::from_rgb(224, 190, 120))
                    } else {
                        ("ON DEVICE", egui::Color32::from_rgb(150, 165, 181))
                    };
                    ui.label(egui::RichText::new(label).size(9.0).strong().color(color));
                },
            );
        });
    }

    fn chat_screen(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .id_salt("conversation")
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                if self.chat_history.is_empty() {
                    ui.add_space(72.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new("What can I help with?")
                                .size(25.0)
                                .strong()
                                .color(egui::Color32::WHITE),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(
                                "Ask anything. Your conversations stay on this device.",
                            )
                            .size(13.0)
                            .color(egui::Color32::from_rgb(170, 178, 190)),
                        );
                        ui.add_space(28.0);
                    });
                }

                for message in &self.chat_history {
                    match message.role {
                        Role::User => {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                                egui::Frame::new()
                                    .fill(egui::Color32::from_rgb(45, 105, 158))
                                    .corner_radius(egui::CornerRadius { nw: 18, ne: 18, sw: 18, se: 4 })
                                    .inner_margin(egui::Margin::symmetric(14, 11))
                                    .show(ui, |ui| {
                                        ui.set_max_width(ui.available_width() * 0.86);
                                        ui.add(egui::Label::new(
                                            egui::RichText::new(&message.content).size(14.0)
                                                .color(egui::Color32::WHITE)
                                        ).wrap());
                                    });
                            });
                        }
                        Role::Assistant => {
                            ui.horizontal(|ui| {
                                egui::Frame::new()
                                    .fill(egui::Color32::from_rgb(72, 116, 157))
                                    .corner_radius(egui::CornerRadius::same(20))
                                    .inner_margin(egui::Margin::same(5))
                                    .show(ui, |ui| {
                                        ui.label(egui::RichText::new("✦").size(13.0).strong().color(egui::Color32::WHITE));
                                    });
                                ui.label(egui::RichText::new("AURA").size(10.0).strong()
                                    .color(egui::Color32::from_rgb(170, 178, 190)));
                            });
                            egui::Frame::new()
                                .fill(egui::Color32::from_rgb(24, 24, 24))
                                .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(48, 52, 60)))
                                .corner_radius(egui::CornerRadius { nw: 18, ne: 18, sw: 18, se: 4 })
                                .inner_margin(egui::Margin::symmetric(14, 12))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    if message.content.contains("```") {
                                        ui.add(egui::Label::new(
                                            egui::RichText::new(&message.content).monospace().size(13.0)
                                        ).wrap());
                                    } else {
                                        ui.add(egui::Label::new(
                                            egui::RichText::new(&message.content).size(14.0)
                                        ).wrap());
                                    }
                                });
                            ui.horizontal(|ui| {
                                if ui.small_button("Copy").clicked() {
                                    ui.ctx().copy_text(message.content.clone());
                                }
                            });
                        }
                    }
                    ui.add_space(14.0);
                }

                if self.inference_busy {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("A")
                                .size(12.0)
                                .strong()
                                .color(egui::Color32::from_rgb(150, 190, 220)),
                        );
                        ui.label(
                            egui::RichText::new("Thinking…")
                                .size(13.0)
                                .color(egui::Color32::from_rgb(170, 178, 190)),
                        );
                    });
                }
            });
    }

    fn composer(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let mode_label = if self.code_mode { "Code mode on" } else { "</> Code" };
            let mode_color = if self.code_mode {
                egui::Color32::from_rgb(120, 174, 220)
            } else {
                egui::Color32::from_rgb(170, 178, 190)
            };
            if ui
                .button(egui::RichText::new(mode_label).size(11.0).color(mode_color))
                .clicked()
            {
                self.code_mode = !self.code_mode;
            }
            if !self.inference_ready {
                ui.label(
                    egui::RichText::new("Choose a model to begin")
                        .size(10.0)
                        .color(egui::Color32::from_rgb(150, 158, 170)),
                );
            }
        });

        ui.add_space(6.0);
        egui::Frame::new()
            .fill(egui::Color32::from_rgb(31, 31, 31))
            .stroke(egui::Stroke::new(
                1.0,
                egui::Color32::from_rgb(64, 64, 64),
            ))
            .corner_radius(egui::CornerRadius::same(22))
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let enabled = self.inference_ready && !self.inference_busy;
                    let input_width = (ui.available_width() - 54.0).max(80.0);
                    let response = ui.add_enabled(
                        enabled,
                        egui::TextEdit::multiline(&mut self.chat_input)
                            .desired_width(input_width)
                            .desired_rows(1)
                            .hint_text(if self.inference_ready {
                                "Message AURA AI"
                            } else {
                                "Install a model first"
                            }),
                    );
                    let send_clicked = ui
                        .add_enabled(
                            enabled && !self.chat_input.trim().is_empty(),
                            egui::Button::new(
                                egui::RichText::new("↑")
                                    .size(21.0)
                                    .strong()
                                    .color(egui::Color32::WHITE),
                            )
                            .min_size(egui::vec2(42.0, 42.0)),
                        )
                        .clicked();
                    let submit_shortcut = response.lost_focus()
                        && ui.input(|input| {
                            input.key_pressed(egui::Key::Enter) && input.modifiers.ctrl
                        });
                    if send_clicked || submit_shortcut {
                        self.send_prompt();
                    }
                });
            });
        ui.add_space(6.0);
    }

    fn models_screen(&mut self, ui: &mut egui::Ui) {
        ui.heading("Models");
        ui.label(
            egui::RichText::new("Download once. AURA keeps the model in private app storage for future offline use.")
                .size(12.0)
                .color(egui::Color32::from_rgb(170, 178, 190)),
        );
        ui.add_space(16.0);

        for model in MODELS {
            let is_qwen = model.id == ModelId::Qwen05B;
            egui::Frame::group(ui.style())
                .fill(egui::Color32::from_rgb(24, 24, 24))
                .stroke(egui::Stroke::new(
                    1.0,
                    if model.recommended {
                        egui::Color32::from_rgb(80, 116, 145)
                    } else {
                        egui::Color32::from_rgb(58, 64, 74)
                    },
                ))
                .corner_radius(egui::CornerRadius::same(14))
                .inner_margin(egui::Margin::same(14))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new(model.name).size(15.0).strong());
                            ui.label(
                                egui::RichText::new(model.family)
                                    .size(10.0)
                                    .color(egui::Color32::from_rgb(151, 177, 201)),
                            );
                        });
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                if model.recommended {
                                    ui.label(
                                        egui::RichText::new("RECOMMENDED")
                                            .size(9.0)
                                            .strong()
                                            .color(egui::Color32::from_rgb(139, 190, 155)),
                                    );
                                }
                            },
                        );
                    });
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(model.description)
                            .size(11.0)
                            .color(egui::Color32::from_rgb(180, 187, 198)),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(model.size)
                            .size(10.0)
                            .color(egui::Color32::from_rgb(151, 177, 201)),
                    );
                    ui.add_space(8.0);
                    if is_qwen {
                        let button_label = if self.inference_ready {
                            "Loaded · Ready"
                        } else if self.inference_loading {
                            "Loading model…"
                        } else if self.download_busy {
                            "Downloading…"
                        } else {
                            if self.model_path.is_file() { "Load saved model" } else { "Download model once" }
                        };
                        if ui
                            .add_enabled(
                                !self.download_busy
                                    && !self.inference_loading
                                    && !self.inference_ready,
                                egui::Button::new(button_label),
                            )
                            .clicked()
                        {
                            self.start_qwen_download();
                        }
                        if self.download_busy {
                            if let Some((downloaded, total)) = self.download_progress {
                                if let Some(total) = total.filter(|value| *value > 0) {
                                    ui.add(
                                        egui::ProgressBar::new(downloaded as f32 / total as f32)
                                            .show_percentage(),
                                    );
                                }
                                let downloaded_mb = downloaded / (1024 * 1024);
                                let total_text = total
                                    .map(|value| format!(" / {} MB", value / (1024 * 1024)))
                                    .unwrap_or_default();
                                ui.label(
                                    egui::RichText::new(format!("{downloaded_mb} MB{total_text}"))
                                        .size(10.0)
                                        .color(egui::Color32::from_rgb(170, 178, 190)),
                                );
                            }
                        }
                    } else {
                        ui.add_enabled(false, egui::Button::new("Coming soon"));
                    }
                });
            ui.add_space(10.0);
        }

        ui.add_space(12.0);
        ui.heading("Model families");
        ui.label(
            egui::RichText::new("Families to evaluate for local GGUF downloads. Each exact model still needs a phone size and chat template check.")
                .size(11.0)
                .color(egui::Color32::from_rgb(160, 169, 181)),
        );
        ui.add_space(8.0);
        let families = [
            ("Q", "Qwen", "Available"),
            ("L", "LFM", "Open weights"),
            ("M", "Mistral", "Open weights"),
            ("H", "Hermes", "Fine tunes"),
            ("L", "Llama", "Coming soon"),
            ("G", "Gemma", "Coming soon"),
            ("N", "Nemotron", "Open weights"),
            ("P", "Phi", "Open weights"),
            ("D", "DeepSeek", "Open weights"),
            ("G", "GLM", "Open weights"),
            ("N", "Next", "Exact variant needed"),
            ("Z", "Zeta", "Exact model needed"),
            ("S", "Supernova", "Exact model needed"),
            ("J", "Jan", "AI app, not a model"),
            ("C", "ChatGPT", "Cloud models, not downloadable"),
        ];
        for chunk in families.chunks(3) {
            ui.horizontal(|ui| {
                for (mark, name, state) in chunk {
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgb(24, 24, 24))
                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(48, 52, 60)))
                        .corner_radius(egui::CornerRadius::same(10))
                        .inner_margin(egui::Margin::symmetric(8, 8))
                        .show(ui, |ui| {
                            ui.set_min_width(88.0);
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(*mark).size(13.0).strong()
                                    .color(egui::Color32::from_rgb(135, 177, 215)));
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new(*name).size(11.0).strong());
                                    ui.label(egui::RichText::new(*state).size(8.0)
                                        .color(egui::Color32::from_rgb(150, 158, 170)));
                                });
                            });
                        });
                }
            });
            ui.add_space(6.0);
        }
        ui.label(
            egui::RichText::new("Jan is an app, and ChatGPT weights are not offered as local GGUF downloads. Next, Zeta and Supernova need an exact model name before they can be added safely.")
                .size(10.0)
                .color(egui::Color32::from_rgb(150, 158, 170)),
        );
    }

    fn settings_screen(&mut self, ui: &mut egui::Ui) {
        ui.heading("Settings");
        ui.add_space(12.0);
        setting_row(ui, "AI inference", "On this device");
        setting_row(ui, "Account", "Not required");
        setting_row(ui, "Cloud AI APIs", "Not used");
        setting_row(ui, "Model storage", "Saved in app private storage");
        setting_row(ui, "Model source", "Playovia R2");
        setting_row(ui, "Selected model", "Qwen 2.5 0.5B");
        ui.add_space(14.0);
        ui.label(
            egui::RichText::new(
                "Your prompts are processed on this phone. Internet is needed only for the first model download. The model stays in app private storage and can be loaded again without downloading it again.",
            )
            .size(12.0)
            .color(egui::Color32::from_rgb(170, 178, 190)),
        );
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
                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        ui.label(
                            egui::RichText::new(value)
                                .size(11.0)
                                .color(egui::Color32::from_rgb(170, 178, 190)),
                        );
                    },
                );
            });
        });
    ui.add_space(6.0);
}

impl eframe::App for AuraApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        Self::apply_theme(ctx);
        self.poll_background_tasks(ctx);

        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::new()
                    .fill(egui::Color32::BLACK)
                    .inner_margin(egui::Margin::symmetric(16, 8)),
            )
            .show(ctx, |ui| {
                // Keep the app header clear of Android's status bar.
                ui.add_space(26.0);
                self.header(ui);
            });

        if self.tab == Tab::Chat {
            egui::TopBottomPanel::bottom("chat_composer")
                .frame(
                    egui::Frame::new()
                        .fill(egui::Color32::BLACK)
                        .inner_margin(egui::Margin::symmetric(14, 8)),
                )
                .show(ctx, |ui| self.composer(ui));
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(egui::Color32::BLACK)
                    .inner_margin(egui::Margin::symmetric(18, 8)),
            )
            .show(ctx, |ui| {
                match self.tab {
                    Tab::Chat => self.chat_screen(ui),
                    Tab::Models => {
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| self.models_screen(ui));
                    }
                    Tab::Settings => {
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| self.settings_screen(ui));
                    }
                }
                if !self.status.is_empty() && self.tab != Tab::Chat {
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(&self.status)
                            .size(10.0)
                            .color(egui::Color32::from_rgb(151, 177, 201)),
                    );
                }
            });
    }
}
