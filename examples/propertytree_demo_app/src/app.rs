
pub struct PropertyTreeDemoApp {
    pub target_selector: crate::targets::TargetSelector,
}

impl PropertyTreeDemoApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            target_selector: Default::default(),
        }
    }
}

impl eframe::App for PropertyTreeDemoApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("propertytree:top").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                self.target_selector.selector_ui(ui);
                
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::widgets::global_theme_preference_buttons(ui);
                    ui.separator();
                });
            });

        });

        egui::SidePanel::left("propertytree:editor").min_width(480.0).show(ctx, |ui| {
            self.target_selector.text_ui(ui);
        });
        
        egui::CentralPanel::default().show(ctx, |ui| {
            self.target_selector.display_ui(ui);
        });
    }
}
