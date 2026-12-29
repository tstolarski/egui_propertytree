
use std::borrow::Cow;

use crate::{PropertyDisplay, field::FieldContext};


impl PropertyDisplay for str {
    fn type_name() -> Cow<'static, str> {
        Cow::Borrowed("str")
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(if self.len() > 10 {
            format!("{:?} {{{}}}", format!("{}...", &self[0..7]), self.len())
        } else {
            format!("{:?} {{{}}}", self, self.len())
        })
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        // todo: use better display for strings
        ui.label(self)
    }

    fn expanded_ui_mut(&mut self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        // todo: use better display for strings
        ui.label(&*self)
    }
}

impl PropertyDisplay for &str {
    fn type_name() -> Cow<'static, str> {
        Cow::Borrowed("&str")
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(if self.len() > 10 {
            format!("{:?} {{{}}}", format!("{}...", &self[0..7]), self.len())
        } else {
            format!("{:?} {{{}}}", self, self.len())
        })
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        // todo: use better display for strings
        ui.label(*self)
    }

    fn expanded_ui_mut(&mut self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        // todo: use better display for strings
        ui.label(*self)
    }
}

impl PropertyDisplay for String {
    fn type_name() -> Cow<'static, str> {
        Cow::Borrowed("String")
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(if self.len() > 10 {
            format!("{:?} {{{}}}", format!("{}...", &self[0..7]), self.len())
        } else {
            format!("{:?} {{{}}}", self, self.len())
        })
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        // todo: use better display for strings
        ui.label(self)
    }

    fn expanded_ui_mut(&mut self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        // todo: use better display for strings
        ui.label(&*self)
    }
}
