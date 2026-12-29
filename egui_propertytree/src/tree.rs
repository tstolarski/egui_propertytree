use std::borrow::Cow;
use std::rc::Rc;

use crate::PropertyDisplay;
use crate::field::{FieldContext, FieldKind};
use crate::settings::{DefaultPropertyTreeSettings, PropertyTreeSettings};


pub struct PropertyTree<'target, 'settings, T: PropertyDisplay> {
    target: &'target T,
    settings: Rc<dyn PropertyTreeSettings + 'settings>,
}

impl <'target, 'settings, T: PropertyDisplay> PropertyTree<'target, 'settings, T> {
    pub fn new(target: &'target T) -> Self {
        Self {
            target,
            settings: Rc::new(DefaultPropertyTreeSettings),
        }
    }

    pub fn with_settings<S: PropertyTreeSettings + 'settings>(mut self, settings: S) -> Self {
        self.settings = Rc::new(settings);
        self
    }
}

impl<'target, 'settings, T: PropertyDisplay> egui::Widget for PropertyTree<'target, 'settings, T> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        self.target.expanded_ui(
            &FieldContext {
                name: Cow::Borrowed(""),
                kind: FieldKind::PublicGeneral,
                depth: 0,
                settings: self.settings.clone(),
            },
            ui
        )
    }
}
