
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
        let mut nonmut_ref = self;
        ui.add(
            egui::TextEdit::multiline(&mut nonmut_ref)
            .desired_width(f32::INFINITY)
        )
    }

    fn expanded_ui_mut(&mut self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        let mut nonmut_ref = &*self;
        ui.add(
            egui::TextEdit::multiline(&mut nonmut_ref)
            .desired_width(f32::INFINITY)
        )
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
        let mut nonmut_ref = *self;
        ui.add(
            egui::TextEdit::multiline(&mut nonmut_ref)
        )
    }

    fn expanded_ui_mut(&mut self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.add(
            egui::TextEdit::multiline(self)
            .desired_width(f32::INFINITY)
        )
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
        ui.add(
            egui::TextEdit::multiline(&mut self.as_str())
            .desired_width(f32::INFINITY)
        )
    }

    fn expanded_ui_mut(&mut self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.add(
            egui::TextEdit::multiline(self)
            .desired_width(f32::INFINITY)
        )
    }
}
