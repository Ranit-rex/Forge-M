use crate::models::{ModelId, MODELS};
use eframe::egui;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Chat,
    Models,
    Settings,
}

pub struct AuraApp {
    tab: Tab,
    selected_model: ModelId,
    prompt: String,
}

impl Default for AuraApp {
    fn default() -> Self {
        Self {
            tab: Tab::Chat,
            selected_model: ModelId::Qwen15B,
            prompt: String::new(),
        }
    }
}

impl AuraApp {
    fn apply_theme(ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::from_rgb(10, 12, 17);
        visuals.window_fill = egui::Color32::from_rgb(18, 21, 28);
        visuals.extreme_bg_color = egui::Color32::from_rgb(7, 9, 13);
        visuals.faint_bg_color = egui::Color32::from_rgb(24, 28, 36);
        visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(21, 25, 33);
        visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(29, 35, 45);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(39, 48, 62);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(65, 105, 150);
        visuals.selection.bg_fill = egui::Color32::from_rgb(53, 105, 160);
        visuals.widgets.noninteractive.fg_stroke.color = egui::Color32::from_rgb(222, 228, 237);
        visuals.widgets.inactive.fg_stroke.color = egui::Color32::from_rgb(226, 232, 240);
        visuals.widgets.hovered.fg_stroke.color = egui::Color32::WHITE;
        visuals.widgets.active.fg_stroke.color = egui::Color32::WHITE;
        ctx.set_visuals(visuals);
    }

    fn header(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading(egui::RichText::new("AURA").size(25.0).strong().color(egui::Color32::WHITE));
            ui.label(egui::RichText::new("AI").size(25.0).strong().color(egui::Color32::from_rgb(116, 174, 226)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new("ON DEVICE · PRIVATE").size(10.0).strong().color(egui::Color32::from_rgb(133, 190, 160)));
            });
        });
        ui.add_space(8.0);
        ui.separator();
    }

    fn navigation(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for (tab, label) in [(Tab::Chat, "Chat"), (Tab::Models, "Models"), (Tab::Settings, "Settings")] {
                let selected = self.tab == tab;
                if ui.selectable_label(selected, egui::RichText::new(label).size(14.0).strong()).clicked() {
                    self.tab = tab;
                }
            }
        });
        ui.add_space(12.0);
    }

    fn chat_screen(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(28.0);
            ui.label(egui::RichText::new("Your AI. Your phone.").size(25.0).strong());
            ui.add_space(6.0);
            ui.label(egui::RichText::new("Private conversations, powered on your device.").size(13.0).color(egui::Color32::from_rgb(155, 165, 180)));
            ui.add_space(24.0);
        });

        egui::Frame::group(ui.style())
            .fill(egui::Color32::from_rgb(20, 25, 33))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(43, 51, 64)))
            .corner_radius(egui::CornerRadius::same(16))
            .inner_margin(egui::Margin::same(18))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("✦").size(22.0).color(egui::Color32::from_rgb(116, 174, 226)));
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("No model installed yet").size(16.0).strong());
                        ui.label(egui::RichText::new("Choose a model to start your first offline chat.").size(12.0).color(egui::Color32::from_rgb(155, 165, 180)));
                    });
                });
                ui.add_space(14.0);
                if ui.add_sized([ui.available_width(), 44.0], egui::Button::new(egui::RichText::new("Explore AI models  →").strong())).clicked() {
                    self.tab = Tab::Models;
                }
            });

        ui.add_space(22.0);
        ui.label(egui::RichText::new("WHAT YOU CAN DO").size(10.0).strong().color(egui::Color32::from_rgb(130, 145, 164)));
        ui.add_space(8.0);
        for (title, detail) in [
            ("Ask anything", "Get help with ideas, learning and everyday questions."),
            ("Work with documents", "Summarize and understand files on your phone."),
            ("Keep your chats private", "Your prompts stay on device when local inference is enabled."),
        ] {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("•").size(18.0).color(egui::Color32::from_rgb(116, 174, 226)));
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(title).strong().size(13.0));
                    ui.label(egui::RichText::new(detail).size(11.0).color(egui::Color32::from_rgb(155, 165, 180)));
                });
            });
            ui.add_space(9.0);
        }

        ui.add_space(12.0);
        ui.add_enabled_ui(false, |ui| {
            ui.add(egui::TextEdit::singleline(&mut self.prompt).hint_text("Install a model to start chatting…").desired_width(f32::INFINITY));
        });
        ui.label(egui::RichText::new("Chat generation will be enabled after the local inference runtime is integrated.").size(10.0).color(egui::Color32::from_rgb(130, 145, 164)));
    }

    fn models_screen(&mut self, ui: &mut egui::Ui) {
        ui.heading("Choose your model");
        ui.label(egui::RichText::new("Models are separate downloads, so the app stays small.").size(12.0).color(egui::Color32::from_rgb(155, 165, 180)));
        ui.add_space(16.0);

        for model in MODELS {
            let selected = self.selected_model == model.id;
            egui::Frame::group(ui.style())
                .fill(if selected { egui::Color32::from_rgb(24, 34, 47) } else { egui::Color32::from_rgb(18, 22, 29) })
                .stroke(egui::Stroke::new(if selected { 1.5 } else { 1.0 }, if selected { egui::Color32::from_rgb(83, 139, 194) } else { egui::Color32::from_rgb(43, 51, 64) }))
                .corner_radius(egui::CornerRadius::same(14))
                .inner_margin(egui::Margin::same(14))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new(model.name).size(15.0).strong());
                            ui.label(egui::RichText::new(model.family).size(10.0).color(egui::Color32::from_rgb(143, 165, 190)));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if model.recommended {
                                ui.label(egui::RichText::new("RECOMMENDED").size(9.0).strong().color(egui::Color32::from_rgb(133, 190, 160)));
                            }
                        });
                    });
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new(model.description).size(11.0).color(egui::Color32::from_rgb(173, 182, 195)));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(model.size).size(10.0).color(egui::Color32::from_rgb(143, 165, 190)));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button(if selected { "Selected" } else { "Select" }).clicked() {
                                self.selected_model = model.id;
                            }
                        });
                    });
                });
            ui.add_space(10.0);
        }

        ui.add_space(8.0);
        ui.label(egui::RichText::new("Model downloads and local inference are being added next. No model is downloaded by this build yet.").size(10.0).color(egui::Color32::from_rgb(130, 145, 164)));
    }

    fn settings_screen(&mut self, ui: &mut egui::Ui) {
        ui.heading("Settings");
        ui.label(egui::RichText::new("AURA AI is being built for private, on device use.").size(12.0).color(egui::Color32::from_rgb(155, 165, 180)));
        ui.add_space(16.0);
        setting_row(ui, "AI processing", "On device only · planned");
        setting_row(ui, "Account", "Not required");
        setting_row(ui, "Cloud AI APIs", "Not used");
        setting_row(ui, "Selected model", match self.selected_model {
            ModelId::Qwen15B => "Qwen 2.5 1.5B",
            ModelId::Gemma1B => "Gemma 3 1B",
            ModelId::Llama3B => "Llama 3.2 3B",
        });
        ui.add_space(16.0);
        ui.label(egui::RichText::new("Privacy note").strong().size(14.0));
        ui.label(egui::RichText::new("The app shell does not send chat prompts anywhere. Local model execution, private model storage and chat history will be connected in upcoming milestones.").size(11.0).color(egui::Color32::from_rgb(155, 165, 180)));
        ui.add_space(20.0);
        ui.label(egui::RichText::new("AURA AI · Early development build").size(10.0).color(egui::Color32::from_rgb(120, 132, 148)));
    }
}

fn setting_row(ui: &mut egui::Ui, title: &str, value: &str) {
    egui::Frame::group(ui.style())
        .fill(egui::Color32::from_rgb(18, 22, 29))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(title).size(12.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(value).size(11.0).color(egui::Color32::from_rgb(155, 165, 180)));
                });
            });
        });
    ui.add_space(6.0);
}

impl eframe::App for AuraApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        Self::apply_theme(ctx);
        egui::TopBottomPanel::top("top_bar")
            .frame(egui::Frame::new().fill(egui::Color32::from_rgb(10, 12, 17)).inner_margin(egui::Margin::symmetric(18, 14)))
            .show(ctx, |ui| self.header(ui));

        egui::TopBottomPanel::bottom("navigation")
            .frame(egui::Frame::new().fill(egui::Color32::from_rgb(10, 12, 17)).inner_margin(egui::Margin::symmetric(18, 12)))
            .show(ctx, |ui| self.navigation(ui));

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(egui::Color32::from_rgb(10, 12, 17)).inner_margin(egui::Margin::symmetric(18, 12)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match self.tab {
                    Tab::Chat => self.chat_screen(ui),
                    Tab::Models => self.models_screen(ui),
                    Tab::Settings => self.settings_screen(ui),
                });
            });
    }
}
