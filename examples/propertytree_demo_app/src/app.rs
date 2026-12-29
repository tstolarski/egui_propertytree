
pub struct PropertyTreeDemoApp {

}

impl PropertyTreeDemoApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self {

        }
    }
}

impl eframe::App for PropertyTreeDemoApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add(
                egui_propertytree::PropertyTreeWidget::new(
                    &crate::targets::ExampleStructure::default()
                )
            );
        });
    }
}
