
pub struct PropertyTreeDemoApp {
    pub target_selector: crate::targets::TargetSelector,
}

impl PropertyTreeDemoApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            target_selector: Default::default(),
        }
    }
}

impl eframe::App for PropertyTreeDemoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("propertytree:description").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label("This is a demo for ");

                ui.add(egui::Hyperlink::from_label_and_url(
                    "egui_propertytree", "https://github.com/tstolarski/egui_propertytree"
                ));
                
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::widgets::global_theme_preference_buttons(ui);
                    ui.separator();
                });
            });

        });

        egui::TopBottomPanel::top("propertytree:selector").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                self.target_selector.selector_ui(ui);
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
