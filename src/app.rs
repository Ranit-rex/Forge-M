use eframe::egui::{self, Align, Color32, FontId, Layout, RichText, Stroke, Vec2};
use crate::design_tokens as palette;
use crate::routes::Route;
use crate::stream_config::{OUTPUT_ASPECTS, QUALITY_OPTIONS};

fn rgb(c: palette::Rgb) -> Color32 { Color32::from_rgb(c.0, c.1, c.2) }
const DARK_PREVIEW: Color32 = Color32::from_rgb(43, 45, 56);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StudioPage { Studio, Scenes }

pub struct CastDooApp {
    route: Route,
    studio_page: StudioPage,
    quality_index: usize,
    aspect_index: usize,
    stream_server: String,
    stream_key: String,
    notice: String,
    party_code: String,
    ai_enabled: bool,
}

impl Default for CastDooApp {
    fn default() -> Self {
        Self {
            // StreamForgeApp opens Home (16) on a fresh install.
            route: Route::Home,
            studio_page: StudioPage::Studio,
            quality_index: 5,
            aspect_index: 0,
            stream_server: "rtmps://a.rtmp.youtube.com/live2".into(),
            stream_key: String::new(),
            notice: String::new(),
            party_code: String::new(),
            ai_enabled: true,
        }
    }
}

impl CastDooApp {
    fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        egui::Frame::new()
            .fill(rgb(palette::LIGHT_SURFACE))
            .stroke(Stroke::new(1.0, rgb(palette::LIGHT_RULE)))
            .corner_radius(egui::CornerRadius::same(18))
            .inner_margin(14.0)
            .show(ui, add).inner
    }

    fn heading(ui: &mut egui::Ui, title: &str, subtitle: &str) {
        ui.label(RichText::new(title).size(20.0).strong().color(rgb(palette::LIGHT_TEXT)));
        ui.label(RichText::new(subtitle).size(12.0).color(rgb(palette::LIGHT_MUTED)));
        ui.add_space(10.0);
    }

    fn unavailable(&mut self, ui: &mut egui::Ui, feature: &str) {
        ui.label(RichText::new(format!("{feature} Rust engine is not ported yet.")).size(11.0).color(rgb(palette::DANGER)));
    }

    fn studio(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui, "Studio", "Your creator control deck");
        ui.horizontal(|ui| {
            if ui.selectable_label(self.studio_page == StudioPage::Studio, "Studio").clicked() { self.studio_page = StudioPage::Studio; }
            if ui.selectable_label(self.studio_page == StudioPage::Scenes, "Scene").clicked() { self.studio_page = StudioPage::Scenes; }
        });
        if self.studio_page == StudioPage::Scenes {
            Self::card(ui, |ui| {
                ui.label(RichText::new("Scene Studio").size(17.0).strong().color(rgb(palette::LIGHT_TEXT)));
                ui.label(RichText::new("Existing scene projects use schema v4 and retain layer order, transforms, crop, chroma key and media settings.").size(12.0).color(rgb(palette::LIGHT_MUTED)));
                ui.add_space(8.0);
                ui.label("Scene model and JSON compatibility have been ported.");
                ui.label("Visual canvas, drag handles and media renderers are still being migrated.");
            });
            return;
        }

        Self::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("STREAM PREVIEW").size(10.0).strong().color(rgb(palette::LIGHT_MUTED)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new("STUDIO READY").size(10.0).strong().color(rgb(palette::SUCCESS)));
                });
            });
            ui.add_space(8.0);
            egui::Frame::new().fill(DARK_PREVIEW).corner_radius(egui::CornerRadius::same(14)).inner_margin(12.0).show(ui, |ui| {
                ui.set_min_height(180.0);
                ui.with_layout(Layout::centered_and_justified(egui::Direction::TopDown), |ui| {
                    ui.label(RichText::new("CastDoo").size(15.0).strong().color(Color32::WHITE));
                    ui.label(RichText::new("Stream preview").size(18.0).strong().color(Color32::WHITE));
                    ui.label(RichText::new("Capture source is being ported").size(11.0).color(Color32::from_rgb(205,207,218)));
                });
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let w=(ui.available_width()-8.0)/2.0;
                ui.add_enabled(false, egui::Button::new("Go live").fill(rgb(palette::ACCENT)).min_size(Vec2::new(w,46.0)));
                ui.add_enabled(false, egui::Button::new("Record").min_size(Vec2::new(w,46.0)));
            });
            self.unavailable(ui, "MediaProjection / encoder");
        });
        ui.add_space(10.0);

        Self::card(ui, |ui| {
            ui.label(RichText::new("Stream platform").strong().color(rgb(palette::LIGHT_TEXT)));
            ui.add_space(6.0);
            ui.label(RichText::new("RTMP / RTMPS server").size(11.0).color(rgb(palette::LIGHT_MUTED)));
            ui.text_edit_singleline(&mut self.stream_server);
            ui.label(RichText::new("Stream key").size(11.0).color(rgb(palette::LIGHT_MUTED)));
            ui.add(egui::TextEdit::singleline(&mut self.stream_key).password(true));
            ui.label(RichText::new("The original app keeps the stream key on device.").size(10.0).color(rgb(palette::LIGHT_MUTED)));
        });
        ui.add_space(10.0);

        Self::card(ui, |ui| {
            ui.label(RichText::new("Video quality").strong().color(rgb(palette::LIGHT_TEXT)));
            egui::ComboBox::from_id_salt("castdoo_quality")
                .selected_text(QUALITY_OPTIONS[self.quality_index].label)
                .show_ui(ui, |ui| {
                    for (i,q) in QUALITY_OPTIONS.iter().enumerate() {
                        ui.selectable_value(&mut self.quality_index,i,q.label);
                    }
                });
            ui.add_space(8.0);
            ui.label(RichText::new("Output aspect").strong().color(rgb(palette::LIGHT_TEXT)));
            egui::ComboBox::from_id_salt("castdoo_aspect")
                .selected_text(OUTPUT_ASPECTS[self.aspect_index].id)
                .show_ui(ui, |ui| {
                    for (i,a) in OUTPUT_ASPECTS.iter().enumerate() {
                        ui.selectable_value(&mut self.aspect_index,i,a.id);
                    }
                });
            let q=QUALITY_OPTIONS[self.quality_index];
            ui.label(RichText::new(format!("{} × {} · {} FPS · {} Mbps",q.width,q.height,q.fps,q.bitrate/1_000_000)).size(11.0).color(rgb(palette::LIGHT_MUTED)));
            self.unavailable(ui,"Hardware encoder");
        });
        ui.add_space(10.0);
        Self::card(ui, |ui| {
            ui.label(RichText::new("Audio").strong().color(rgb(palette::LIGHT_TEXT)));
            ui.label("Microphone gain · Game audio · Noise cancellation");
            self.unavailable(ui,"Audio capture and mixer");
        });
        if !self.notice.is_empty() { ui.label(RichText::new(&self.notice).color(rgb(palette::DANGER))); }
    }

    fn home(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui, "Home", "Everything for your stream, one tap away");
        Self::card(ui, |ui| {
            ui.label(RichText::new("Your control deck").size(18.0).strong().color(rgb(palette::LIGHT_TEXT)));
            ui.label(RichText::new("Studio · Recordings · Party · Chat").size(12.0).color(rgb(palette::LIGHT_MUTED)));
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button("Studio").clicked() { self.route=Route::Studio; }
                if ui.button("Recordings").clicked() { self.route=Route::Recordings; }
                if ui.button("Party").clicked() { self.route=Route::Party; }
                if ui.button("Chat").clicked() { self.route=Route::Chat; }
            });
        });
        ui.add_space(10.0);
        Self::card(ui, |ui| {
            ui.label(RichText::new("Hang out").size(17.0).strong().color(rgb(palette::LIGHT_TEXT)));
            ui.add_space(8.0);
            ui.label("Party room");
            ui.label(RichText::new("Talk live with your friends").size(11.0).color(rgb(palette::LIGHT_MUTED)));
            if ui.button("Open Party").clicked() { self.route=Route::Party; }
            ui.separator();
            ui.label("Friends chat");
            ui.label(RichText::new("Messages, calls and shared clips").size(11.0).color(rgb(palette::LIGHT_MUTED)));
            if ui.button("Open Chat").clicked() { self.route=Route::Chat; }
        });
        ui.add_space(10.0);
        Self::card(ui, |ui| {
            ui.label(RichText::new("Quick access").strong().color(rgb(palette::LIGHT_TEXT)));
            ui.horizontal_wrapped(|ui| {
                if ui.button("Notifications").clicked() { self.route=Route::Notifications; }
                if ui.button("Settings").clicked() { self.route=Route::Settings; }
                if ui.button("Creator profile").clicked() { self.route=Route::Creator; }
                if self.ai_enabled && ui.button("CastDoo AI").clicked() { self.route=Route::PlayoviaAi; }
            });
        });
    }

    fn party(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui,"Party","Voice rooms and community");
        Self::card(ui,|ui| {
            ui.label(RichText::new("Create a party room").strong().color(rgb(palette::LIGHT_TEXT)));
            ui.label("Start a room and invite your friends.");
            ui.add_enabled(false,egui::Button::new("Create room").fill(rgb(palette::ACCENT)));
            self.unavailable(ui,"PartyVoice / WebRTC");
        });
        ui.add_space(10.0);
        Self::card(ui,|ui| {
            ui.label(RichText::new("Join with room code").strong().color(rgb(palette::LIGHT_TEXT)));
            ui.text_edit_singleline(&mut self.party_code);
            ui.add_enabled(false,egui::Button::new("Join party"));
        });
    }

    fn creator(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui,"Creator","Your CastDoo account and creator space");
        Self::card(ui,|ui| {
            ui.label(RichText::new("Creator profile").size(17.0).strong().color(rgb(palette::LIGHT_TEXT)));
            ui.label("Profile · Friends · Recordings · Subscription");
            ui.add_space(8.0);
            if ui.button("Account").clicked() { self.route=Route::AccountProfile; }
            if ui.button("Settings").clicked() { self.route=Route::Settings; }
            if ui.button("Find creators").clicked() { self.route=Route::CreatorSearch; }
            if ui.button("Help and safety").clicked() { self.route=Route::Help; }
        });
    }

    fn secondary_route(&mut self, ui: &mut egui::Ui) {
        let route=self.route;
        Self::heading(ui,route.label(),"CastDoo feature");
        Self::card(ui,|ui| {
            ui.label(RichText::new(route.label()).strong().color(rgb(palette::LIGHT_TEXT)));
            ui.label("This screen is mapped to the original StreamForge route ID. Its native Rust feature implementation is being migrated.");
            ui.label(RichText::new(format!("Original route ID: {}",route.id())).size(11.0).color(rgb(palette::LIGHT_MUTED)));
            if ui.button("Back to Home").clicked() { self.route=Route::Home; }
        });
    }
}

impl eframe::App for CastDooApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx=ui.ctx().clone();
        ctx.set_visuals(egui::Visuals::light());
        let mut style=(*ctx.style_of(egui::Theme::Light)).clone();
        style.text_styles.insert(egui::TextStyle::Body,FontId::proportional(14.0));
        style.spacing.item_spacing=Vec2::new(8.0,8.0);
        style.visuals.panel_fill=rgb(palette::LIGHT_BACKGROUND);
        style.visuals.window_fill=rgb(palette::LIGHT_SURFACE);
        style.visuals.widgets.inactive.corner_radius=egui::CornerRadius::same(10);
        ctx.set_style_of(egui::Theme::Light,style);

        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("CastDoo").size(20.0).strong().color(rgb(palette::LIGHT_TEXT)));
                ui.with_layout(Layout::right_to_left(Align::Center),|ui| {
                    ui.label(RichText::new("Creator workspace").size(11.0).color(rgb(palette::LIGHT_MUTED)));
                });
            });
            ui.separator();
            egui::ScrollArea::vertical().auto_shrink([false,false]).show(ui,|ui| {
                match self.route {
                    Route::Studio => self.studio(ui),
                    Route::Home => self.home(ui),
                    Route::Party => self.party(ui),
                    Route::Creator => self.creator(ui),
                    _ => self.secondary_route(ui),
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                let destinations=Route::bottom_navigation();
                let width=ui.available_width()/destinations.len() as f32;
                for route in destinations {
                    ui.allocate_ui(Vec2::new(width,44.0),|ui| {
                        ui.with_layout(Layout::top_down(Align::Center),|ui| {
                            let selected=self.route==route;
                            if ui.selectable_label(selected,RichText::new(route.label()).size(12.0).color(if selected {rgb(palette::ACCENT)} else {rgb(palette::LIGHT_MUTED)})).clicked() {
                                self.route=route;
                            }
                        });
                    });
                }
            });
        });
    }
}
