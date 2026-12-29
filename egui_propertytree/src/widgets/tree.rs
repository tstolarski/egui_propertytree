use crate::PropertyTree;

pub struct PropertyTreeWidget<'a, T: PropertyTree> {
    target: &'a T,
}

impl <'a, T: PropertyTree> PropertyTreeWidget<'a, T> {
    pub fn new(target: &'a T) -> Self {
        Self {
            target
        }
    }
}

impl<'a, T: PropertyTree> egui::Widget for PropertyTreeWidget<'a, T> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        self.target.expanded_ui(ui)
    }
}
