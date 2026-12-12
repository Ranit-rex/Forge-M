use eframe::egui::{self, Align, Color32, FontId, Layout, RichText, Stroke, Vec2};

const BG: Color32 = Color32::from_rgb(240, 242, 246);
const SURFACE: Color32 = Color32::from_rgb(248, 247, 250);
const RAISED: Color32 = Color32::from_rgb(234, 237, 244);
const INK: Color32 = Color32::from_rgb(41, 42, 50);
const MUTED: Color32 = Color32::from_rgb(105, 107, 118);
const PRIMARY: Color32 = Color32::from_rgb(120, 101, 201);
const BLUE: Color32 = Color32::from_rgb(88, 127, 168);
const GREEN: Color32 = Color32::from_rgb(40, 118, 93);
const RED: Color32 = Color32::from_rgb(179, 78, 90);
const DARK: Color32 = Color32::from_rgb(35, 37, 47);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab { Studio, Scenes, Party, Chat, More }

pub struct CastDooApp {
    tab: Tab,
    recording: bool,
    live: bool,
    mic_on: bool,
    camera_on: bool,
    quality: usize,
    scene: usize,
    chat_text: String,
    room_code: String,
    notice: String,
    messages: Vec<String>,
}

impl Default for CastDooApp {
    fn default() -> Self {
        Self {
            tab: Tab::Studio, recording: false, live: false, mic_on: true,
            camera_on: false, quality: 1, scene: 0, chat_text: String::new(),
            room_code: String::new(), notice: String::new(),
            messages: vec!["Welcome to your CastDoo workspace.".into()],
        }
    }
}

impl CastDooApp {
    fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        egui::Frame::new().fill(SURFACE).stroke(Stroke::new(1.0, Color32::from_rgb(218,220,228)))
            .corner_radius(egui::CornerRadius::same(18)).inner_margin(14.0).show(ui, add).inner
    }

    fn heading(ui: &mut egui::Ui, title: &str, subtitle: &str) {
        ui.label(RichText::new(title).size(21.0).strong().color(INK));
        ui.add_space(3.0);
        ui.label(RichText::new(subtitle).size(12.5).color(MUTED));
        ui.add_space(12.0);
    }

    fn action_button(ui: &mut egui::Ui, label: &str, color: Color32) -> egui::Response {
        ui.add_sized([ui.available_width(), 46.0],
            egui::Button::new(RichText::new(label).size(14.0).strong().color(Color32::WHITE))
                .fill(color).corner_radius(egui::CornerRadius::same(13)))
    }

    fn studio(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui, "Studio", "Your creator workspace");
        Self::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("STREAM PREVIEW").size(10.0).strong().color(Color32::from_rgb(190,194,207)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let status = if self.live { "● LIVE" } else if self.recording { "● RECORDING" } else { "READY" };
                    ui.label(RichText::new(status).size(10.0).strong().color(if self.live { RED } else if self.recording { GREEN } else { MUTED }));
                });
            });
            ui.add_space(9.0);
            egui::Frame::new().fill(DARK).corner_radius(egui::CornerRadius::same(14)).inner_margin(12.0).show(ui, |ui| {
                ui.set_min_height(176.0);
                ui.with_layout(Layout::centered_and_justified(egui::Direction::TopDown), |ui| {
                    ui.label(RichText::new("CASTDOO").size(13.0).strong().color(Color32::from_rgb(210,211,224)));
                    ui.label(RichText::new(if self.camera_on { "Camera preview is ready" } else { "Your stream preview" }).size(17.0).strong().color(Color32::WHITE));
                    ui.label(RichText::new("Choose a source to begin").size(11.0).color(Color32::from_rgb(183,186,198)));
                });
            });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 8.0) / 2.0;
                let live_label = if self.live { "End live" } else { "Go live" };
                if ui.add_sized([w, 46.0], egui::Button::new(RichText::new(live_label).strong().color(Color32::WHITE)).fill(if self.live { RED } else { PRIMARY })).clicked() { self.notice = "Live streaming engine is not connected yet; no stream was started.".into(); }
                let rec_label = if self.recording { "Stop recording" } else { "Record" };
                if ui.add_sized([w, 46.0], egui::Button::new(RichText::new(rec_label).strong().color(Color32::WHITE)).fill(if self.recording { RED } else { BLUE })).clicked() { self.notice = "Local recording engine is not connected yet; no recording was started.".into(); }
            });
        });
        if !self.notice.is_empty() { ui.add_space(8.0); ui.label(RichText::new(&self.notice).size(11.0).color(RED)); }
        ui.add_space(12.0);
        Self::card(ui, |ui| {
            ui.label(RichText::new("Studio controls").size(16.0).strong().color(INK));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.selectable_label(self.mic_on, if self.mic_on { "🎙 Mic on" } else { "Mic off" }).clicked() { self.mic_on = !self.mic_on; }
                if ui.selectable_label(self.camera_on, if self.camera_on { "Camera on" } else { "Camera off" }).clicked() { self.camera_on = !self.camera_on; }
            });
            ui.add_space(8.0);
            ui.label(RichText::new("Stream quality").size(12.0).color(MUTED));
            ui.horizontal_wrapped(|ui| {
                for (i, name) in ["720p · 30 FPS", "1080p · 30 FPS", "1080p · 60 FPS"].iter().enumerate() {
                    if ui.selectable_label(self.quality == i, *name).clicked() { self.quality = i; }
                }
            });
            ui.add_space(8.0);
            ui.label(RichText::new("Streaming destination").size(12.0).color(MUTED));
            ui.horizontal(|ui| {
                ui.label("YouTube RTMP");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| { ui.label(RichText::new("Not connected").size(11.0).color(MUTED)); });
            });
        });
        ui.add_space(12.0);
        Self::card(ui, |ui| {
            ui.label(RichText::new("Current scene").size(16.0).strong().color(INK));
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for (i, name) in ["Starting soon", "Gameplay", "Just chatting"].iter().enumerate() {
                    if ui.selectable_label(self.scene == i, *name).clicked() { self.scene = i; }
                }
            });
        });
        ui.add_space(12.0);
        Self::card(ui, |ui| {
            ui.label(RichText::new("Recording settings").size(16.0).strong().color(INK));
            ui.label(RichText::new("Local recording · MP4 · Save to device").size(12.0).color(MUTED));
            ui.add_space(6.0);
            ui.label(RichText::new("Capture engine integration is not connected yet.").size(11.0).color(RED));
        });
    }

    fn scenes(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui, "Scenes", "Set up the look of your stream");
        for (i, name) in ["Starting soon", "Gameplay", "Just chatting", "BRB"].iter().enumerate() {
            Self::card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(*name).strong().color(INK));
                        ui.label(RichText::new(if i == self.scene { "Currently selected" } else { "Scene layout" }).size(11.0).color(MUTED));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button(if i == self.scene { "Selected" } else { "Use scene" }).clicked() { self.scene = i; }
                    });
                });
            });
            ui.add_space(8.0);
        }
        Self::card(ui, |ui| {
            ui.label(RichText::new("Scene editor").strong().color(INK));
            ui.label(RichText::new("Add camera, screen and overlay sources in the scene editor.").size(12.0).color(MUTED));
            ui.add_space(8.0);
            ui.label(RichText::new("Source editing is coming with the Rust capture module.").size(11.0).color(RED));
        });
    }

    fn party(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui, "Party", "Hang out with your community");
        Self::card(ui, |ui| {
            ui.label(RichText::new("Create a party room").size(16.0).strong().color(INK));
            ui.label(RichText::new("Start a voice room and invite your friends.").size(12.0).color(MUTED));
            ui.add_space(10.0);
            if Self::action_button(ui, "Create room", PRIMARY).clicked() { self.notice = "Party room service is not connected yet; no room was created.".into(); }
        });
        ui.add_space(10.0);
        Self::card(ui, |ui| {
            ui.label(RichText::new("Join with room code").strong().color(INK));
            ui.add_space(8.0);
            ui.add_sized([ui.available_width(), 40.0], egui::TextEdit::singleline(&mut self.room_code).hint_text("Enter room code"));
            ui.add_space(8.0);
            if Self::action_button(ui, "Join party", BLUE).clicked() { self.notice = "Party server service is not connected yet; no room was joined.".into(); }
            ui.label(RichText::new("Party server connection is not wired yet.").size(11.0).color(RED));
        });
    }

    fn chat(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui, "Chat", "Messages and creator community");
        let messages = self.messages.clone();
        Self::card(ui, |ui| {
            for msg in &messages { ui.label(RichText::new(msg).size(13.0).color(INK)); }
            ui.separator();
            ui.horizontal(|ui| {
                ui.add_sized([ui.available_width() - 64.0, 38.0], egui::TextEdit::singleline(&mut self.chat_text).hint_text("Write a message"));
                if ui.button("Send").clicked() && !self.chat_text.trim().is_empty() {
                    self.messages.push(std::mem::take(&mut self.chat_text));
                }
            });
            ui.label(RichText::new("Local preview only · chat server is not connected yet.").size(11.0).color(RED));
        });
    }

    fn more(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui, "More", "Your account and app settings");
        for (title, detail) in [
            ("Profile", "Your CastDoo creator profile"),
            ("Friends", "Find and manage friends"),
            ("Recordings", "Your saved local recordings"),
            ("Settings", "Audio, video and app preferences"),
            ("Help and safety", "Support, report and block controls"),
        ] {
            Self::card(ui, |ui| {
                ui.label(RichText::new(title).strong().color(INK));
                ui.label(RichText::new(detail).size(12.0).color(MUTED));
            });
            ui.add_space(8.0);
        }
    }
}

impl eframe::App for CastDooApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::light());
        let mut style = (*ctx.style()).clone();
        style.text_styles.insert(egui::TextStyle::Body, FontId::proportional(14.0));
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.visuals.panel_fill = BG;
        style.visuals.window_fill = SURFACE;
        style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(10);
        ctx.set_style(style);

        egui::TopBottomPanel::top("castdoo_header").frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::symmetric(16, 12))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("CastDoo").size(21.0).strong().color(INK));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(if self.live { "● Live" } else if self.recording { "● Recording" } else { "Studio ready" }).size(11.0).color(if self.live { RED } else if self.recording { GREEN } else { MUTED }));
                });
            });
        });

        egui::TopBottomPanel::bottom("castdoo_navigation").frame(egui::Frame::new().fill(SURFACE).stroke(Stroke::new(1.0, Color32::from_rgb(218,220,228))).inner_margin(egui::Margin::symmetric(5, 8))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                let tabs = [(Tab::Studio, "Studio"), (Tab::Scenes, "Scenes"), (Tab::Party, "Party"), (Tab::Chat, "Chat"), (Tab::More, "More")];
                for (tab, label) in tabs {
                    ui.allocate_ui_with_layout(Vec2::new(ui.available_width()/((5 - tabs_index(tab)) as f32), 48.0), Layout::top_down(Align::Center), |ui| {
                        let selected = self.tab == tab;
                        if ui.selectable_label(selected, RichText::new(format!("{}\n{}", icon, label)).size(11.0).color(if selected { PRIMARY } else { MUTED })).clicked() { self.tab = tab; }
                    });
                }
            });
        });

        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::symmetric(16, 10))).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                match self.tab {
                    Tab::Studio => self.studio(ui),
                    Tab::Scenes => self.scenes(ui),
                    Tab::Party => self.party(ui),
                    Tab::Chat => self.chat(ui),
                    Tab::More => self.more(ui),
                }
            });
        });
    }
}

fn tabs_index(tab: Tab) -> usize {
    match tab { Tab::Studio => 0, Tab::Scenes => 1, Tab::Party => 2, Tab::Chat => 3, Tab::More => 4 }
}
