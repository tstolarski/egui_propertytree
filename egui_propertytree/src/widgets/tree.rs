use crate::PropertyDisplay;

pub struct PropertyTree<'a, T: PropertyDisplay> {
    target: &'a T,
}

impl <'a, T: PropertyDisplay> PropertyTree<'a, T> {
    pub fn new(target: &'a T) -> Self {
        Self {
            target
        }
    }
}

impl<'a, T: PropertyDisplay> egui::Widget for PropertyTree<'a, T> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        self.target.expanded_ui(ui)
    }
}
