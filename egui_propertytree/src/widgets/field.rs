use crate::PropertyDisplay;


pub struct PropertyTreeField<'a, 'b, T: PropertyDisplay> {
    field: &'a T,
    name: &'b str,
    default_open: bool,
}

impl<'a, 'b, T: PropertyDisplay> PropertyTreeField<'a, 'b, T> {
    pub fn new(field: &'a T, name: &'b str, default_open: bool) -> Self {
        Self {
            field,
            name,
            default_open
        }
    }
}

impl<'a, 'b, T: PropertyDisplay> egui::Widget for PropertyTreeField<'a, 'b, T> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let id = ui.make_persistent_id(self.name);

        egui::collapsing_header::CollapsingState::load_with_default_open(
            ui.ctx(),
            id,
            self.default_open
        ).show_header(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(self.name);

                self.field.accessory_ui(ui);
            });
        }).body(|ui| {
            self.field.expanded_ui(ui);
        }).0
    }
}
