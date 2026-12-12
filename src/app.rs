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
    promo_index: usize,
    checklist: [bool; 4],
    next_stream: String,
    friends: Vec<String>,
    recent_chats: Vec<(String, String, u32)>,
    xp: u32,
    streak: u32,
    videos_saved: u32,
    recordings_week: u32,
    storage_gb: f32,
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
            promo_index: 0,
            checklist: [false; 4],
            next_stream: String::new(),
            friends: Vec::new(),
            recent_chats: Vec::new(),
            xp: 0,
            streak: 0,
            videos_saved: 0,
            recordings_week: 0,
            storage_gb: 0.0,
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
        // CastDooHomePage.kt: promo banner, dark control deck, quick jumps, community,
        // activity, week stats, checklist, next stream, help, friends and recent chats.
        let promos = [
            ("Go live in one tap", "Pick a scene, press Go live", Route::Studio, Color32::from_rgb(217,106,157)),
            ("Record in full quality", "Countdown, floating controls, saved here", Route::Studio, Color32::from_rgb(36,111,229)),
            ("Party rooms with friends", "Talk live with up to 8 people", Route::Party, Color32::from_rgb(31,157,116)),
            ("Build scenes your way", "Camera, overlays and chroma key", Route::SceneStudio, Color32::from_rgb(106,86,214)),
        ];
        let promo = promos[self.promo_index % promos.len()];
        Self::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(promo.0).size(18.0).strong().color(Color32::WHITE));
                    ui.label(RichText::new(promo.1).size(12.0).color(Color32::WHITE));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("›").clicked() { self.promo_index=(self.promo_index+1)%promos.len(); }
                    if ui.button("‹").clicked() { self.promo_index=(self.promo_index+promos.len()-1)%promos.len(); }
                });
            });
        });
        ui.add_space(10.0);

        egui::Frame::new().fill(Color32::from_rgb(43,45,56))
            .stroke(Stroke::new(1.0,Color32::from_rgb(69,72,86)))
            .corner_radius(egui::CornerRadius::same(22)).inner_margin(13.0).show(ui,|ui| {
                ui.label(RichText::new("Your control deck").size(19.0).strong().color(Color32::WHITE));
                ui.label(RichText::new("Everything for your stream, one tap away").size(12.0).color(Color32::from_rgb(201,204,218)));
                ui.add_space(8.0);
                let (rect,_) = ui.allocate_exact_size(Vec2::new(ui.available_width(),10.0),egui::Sense::hover());
                let gap=4.0; let count=24.0; let width=(rect.width()-gap*(count-1.0))/count;
                for i in 0..24 {
                    let color=if i<14 {Color32::from_rgb(88,208,163)} else if i<20 {Color32::from_rgb(125,178,255)} else {Color32::from_rgb(240,106,147)};
                    let r=egui::Rect::from_min_size(egui::pos2(rect.left()+i as f32*(width+gap),rect.top()),Vec2::new(width,rect.height()));
                    ui.painter().rect_filled(r,egui::CornerRadius::same(3),Color32::from_rgb(60,63,77));
                    let _=color;
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let pads=[("Go live",Route::Studio,Color32::from_rgb(240,106,147)),("Record",Route::Studio,Color32::from_rgb(76,141,240)),("Scenes",Route::SceneStudio,Color32::from_rgb(142,124,232)),("Party",Route::Party,Color32::from_rgb(63,191,148))];
                    let w=(ui.available_width()-30.0)/4.0;
                    for (label,route,color) in pads {
                        if ui.add_sized([w,62.0],egui::Button::new(RichText::new(label).strong().color(Color32::WHITE)).fill(Color32::from_rgb(56,59,73)).corner_radius(egui::CornerRadius::same(16))).clicked() {
                            self.route=route;
                        }
                        let _=color;
                    }
                });
            });
        ui.add_space(10.0);

        Self::card(ui,|ui| {
            ui.label(RichText::new("Quick jumps").strong().color(rgb(palette::LIGHT_TEXT)));
            ui.horizontal_wrapped(|ui| {
                let chips=[("Studio",Route::Studio),("Recordings",Route::Recordings),("CastDoo AI",Route::PlayoviaAi),("Chat",Route::Chat),("Settings",Route::Settings),("Creator",Route::Creator),("Help",Route::Help)];
                for (label,route) in chips {
                    if route==Route::PlayoviaAi && !self.ai_enabled { continue; }
                    if ui.button(label).clicked(){self.route=route;}
                }
            });
        });
        ui.add_space(10.0);

        ui.label(RichText::new("Hang out").size(17.0).strong().color(rgb(palette::LIGHT_TEXT)));
        ui.horizontal(|ui| {
            let cards=[
                ("Party room","Talk live with up to 8 friends",Route::Party,Color32::from_rgb(31,157,116)),
                ("Friends chat","Messages, calls and shared clips",Route::Chat,Color32::from_rgb(217,106,157)),
                ("Invite friends","Add people from your creator profile",Route::Creator,Color32::from_rgb(36,111,229))
            ];
            let w=(ui.available_width()-16.0)/3.0;
            for (title,subtitle,route,color) in cards {
                egui::Frame::new().fill(color).corner_radius(egui::CornerRadius::same(18)).inner_margin(10.0).show(ui,|ui|{
                    ui.set_min_width(w-20.0);
                    if ui.add_sized([w-20.0,68.0],egui::Button::new(RichText::new(format!("{title}\n{subtitle}")).size(11.0).strong().color(Color32::WHITE)).fill(color)).clicked(){self.route=route;}
                });
            }
        });
        ui.add_space(10.0);

        Self::card(ui,|ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("🔥").size(21.0));
                ui.vertical(|ui|{
                    ui.label(RichText::new(if self.streak==0 {"Start your flame".into()} else {format!("{} day flame",self.streak)}).strong().color(rgb(palette::LIGHT_TEXT)));
                    ui.label(RichText::new(format!("Level {} · {} xp",self.xp/100+1,self.xp)).size(12.0).color(rgb(palette::LIGHT_MUTED)));
                });
                ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                    if ui.button("Activity").clicked(){self.route=Route::Activity;}
                });
            });
        });
        ui.add_space(10.0);

        ui.label(RichText::new("Your activity").size(17.0).strong().color(rgb(palette::LIGHT_TEXT)));
        ui.horizontal(|ui|{
            let stats=[(self.recordings_week.to_string(),"Recorded this week",Color32::from_rgb(208,227,252)),(self.videos_saved.to_string(),"Videos saved",Color32::from_rgb(248,234,223)),(format!("{:.1} GB",self.storage_gb),"Storage used",Color32::from_rgb(230,225,247)),(self.friends.len().to_string(),"Friends",Color32::from_rgb(246,228,237))];
            let w=(ui.available_width()-24.0)/4.0;
            for (value,label,tint) in stats {
                egui::Frame::new().fill(tint).corner_radius(egui::CornerRadius::same(16)).inner_margin(8.0).show(ui,|ui|{
                    ui.set_min_width(w-16.0);
                    ui.label(RichText::new(value).strong().size(16.0).color(rgb(palette::LIGHT_TEXT)));
                    ui.label(RichText::new(label).size(10.0).color(rgb(palette::LIGHT_TEXT)));
                });
            }
        });
        ui.add_space(10.0);

        Self::card(ui,|ui|{
            ui.horizontal(|ui|{
                ui.label(RichText::new("Before you go live").strong().color(rgb(palette::LIGHT_TEXT)));
                ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                    let done=self.checklist.iter().filter(|v|**v).count();
                    ui.label(RichText::new(format!("{done} of 4 ready")).size(11.0).color(rgb(palette::LIGHT_MUTED)));
                });
            });
            for (i,label) in ["Mic and audio checked","Scene picked","Notifications silenced","Phone charging"].iter().enumerate(){
                ui.checkbox(&mut self.checklist[i],*label);
            }
        });
        ui.add_space(10.0);

        Self::card(ui,|ui|{
            ui.label(RichText::new("Next stream").strong().color(rgb(palette::LIGHT_TEXT)));
            ui.add(egui::TextEdit::singleline(&mut self.next_stream).hint_text("Tap to plan one · title, game or time"));
            ui.horizontal_wrapped(|ui|{
                for idea in ["Ranked grind","Chill and chat","Viewer games","Q and A","Giveaway night","Learn something new"]{
                    if ui.small_button(idea).clicked(){self.next_stream=idea.into();}
                }
            });
        });
        ui.add_space(10.0);

        Self::card(ui,|ui|{
            ui.horizontal(|ui|{
                ui.label(RichText::new("Need a hand?").strong().color(rgb(palette::LIGHT_TEXT)));
                ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                    if ui.button("Open").clicked(){self.route=Route::Help;}
                });
            });
            ui.label(RichText::new("Visit the CastDoo Help Center").size(12.0).color(rgb(palette::LIGHT_MUTED)));
        });
        ui.add_space(10.0);

        ui.label(RichText::new("Friends").size(17.0).strong().color(rgb(palette::LIGHT_TEXT)));
        Self::card(ui,|ui|{
            ui.horizontal_wrapped(|ui|{
                if ui.button("＋ Add").clicked(){self.route=Route::Creator;}
                for friend in self.friends.iter().take(12){
                    if ui.button(friend).clicked(){self.route=Route::Chat;}
                }
            });
            if self.friends.is_empty(){ui.label(RichText::new("Friends you add will show up here.").size(12.0).color(rgb(palette::LIGHT_MUTED)));}
        });
        if !self.recent_chats.is_empty(){
            ui.add_space(10.0);
            ui.label(RichText::new("Recent chats").size(17.0).strong().color(rgb(palette::LIGHT_TEXT)));
            Self::card(ui,|ui|{
                for (name,preview,unread) in &self.recent_chats {
                    ui.horizontal(|ui|{
                        ui.vertical(|ui|{
                            ui.label(RichText::new(name).strong().color(rgb(palette::LIGHT_TEXT)));
                            ui.label(RichText::new(preview).size(11.0).color(rgb(palette::LIGHT_MUTED)));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                            if *unread>0{ui.label(RichText::new(unread.to_string()).strong().color(rgb(palette::ACCENT_PINK)));}
                            if ui.button("Open").clicked(){self.route=Route::Chat;}
                        });
                    });
                }
            });
        }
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
