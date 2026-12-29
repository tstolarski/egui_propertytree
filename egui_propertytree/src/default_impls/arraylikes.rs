
use std::borrow::Cow;

use crate::PropertyTree;


impl<T: PropertyTree> PropertyTree for [T] {
    fn type_name() -> Cow<'static, str> {
        Cow::Owned(format!("[{}]", T::type_name()))
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("[{}] {{{}}}", T::type_name(), self.len()))
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (index, value) in self.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("[{}]", index));
                    // todo: rollout logic
                    value.expanded_ui(ui);
                });
            }
        }).response
    }

    fn expanded_ui_mut(&mut self, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (index, value) in self.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("[{}]", index));
                    // todo: rollout logic
                    value.expanded_ui_mut(ui);
                });
            }
        }).response
    }
}

impl<T: PropertyTree, const N: usize> PropertyTree for [T; N] {
    fn type_name() -> Cow<'static, str> {
        Cow::Owned(format!("[{}; {}]", T::type_name(), N))
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("[{}; {}]", T::type_name(), N))
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (index, value) in self.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("[{}]", index));
                    // todo: rollout logic
                    value.expanded_ui(ui);
                });
            }
        }).response
    }

    fn expanded_ui_mut(&mut self, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (index, value) in self.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("[{}]", index));
                    // todo: rollout logic
                    value.expanded_ui_mut(ui);
                });
            }
        }).response
    }
}

impl<T: PropertyTree> PropertyTree for &[T] {
    fn type_name() -> Cow<'static, str> {
        Cow::Owned(format!("&[{}]", T::type_name()))
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("&[{}] {{{}}}", T::type_name(), self.len()))
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (index, value) in self.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("[{}]", index));
                    // todo: rollout logic
                    value.expanded_ui(ui);
                });
            }
        }).response
    }

    fn expanded_ui_mut(&mut self, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (index, value) in self.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("[{}]", index));
                    // todo: rollout logic
                    value.expanded_ui(ui);
                });
            }
        }).response
    }
}

impl<T: PropertyTree> PropertyTree for &mut [T] {
    fn type_name() -> Cow<'static, str> {
        Cow::Owned(format!("&[{}]", T::type_name()))
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("&[{}] {{{}}}", T::type_name(), self.len()))
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (index, value) in self.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("[{}]", index));
                    // todo: rollout logic
                    value.expanded_ui(ui);
                });
            }
        }).response
    }

    fn expanded_ui_mut(&mut self, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (index, value) in self.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("[{}]", index));
                    // todo: rollout logic
                    value.expanded_ui_mut(ui);
                });
            }
        }).response
    }
}

impl<T: PropertyTree> PropertyTree for Vec<T> {
    fn type_name() -> Cow<'static, str> {
        Cow::Owned(format!("Vec<{}>", T::type_name()))
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("Vec<{}> {{{}}}", T::type_name(), self.len()))
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (index, value) in self.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("[{}]", index));
                    // todo: rollout logic
                    value.expanded_ui(ui);
                });
            }
        }).response
    }

    fn expanded_ui_mut(&mut self, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (index, value) in self.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("[{}]", index));
                    // todo: rollout logic
                    value.expanded_ui_mut(ui);
                });
            }
        }).response
    }
}
