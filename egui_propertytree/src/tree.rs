use std::borrow::Cow;
use std::rc::Rc;

use crate::PropertyDisplay;
use crate::field::{FieldContext, FieldKind};
use crate::settings::{PropertyTreeSettings, PropertyTreeSettingProvider};


/// The property tree widget.
/// 
/// You can add it like this:
/// ```rs
/// ui.add(
///     egui_propertytree::PropertyTree::new(&value)  // where value implements [`PropertyDisplay`]
/// );
/// ```
/// 
/// This variant of the property tree is immutable and won't allow any part of the tree to be modified.
/// Use [`PropertyTreeMut`] if you want mutability.
/// 
/// This will not automatically give you a scrollable view. You should wrap it in [`egui::ScrollArea`]
/// if you want that.
pub struct PropertyTree<'target, 'settings, T: PropertyDisplay> {
    target: &'target T,
    settings: Rc<dyn PropertyTreeSettingProvider + 'settings>,
}

impl <'target, 'settings, T: PropertyDisplay> PropertyTree<'target, 'settings, T> {
    pub fn new(target: &'target T) -> Self {
        Self {
            target,
            settings: Rc::new(PropertyTreeSettings::default()),
        }
    }

    pub fn with_settings<S: PropertyTreeSettingProvider + 'settings>(mut self, settings: S) -> Self {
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

/// A mutable version of the [`PropertyTree`] widget.
/// 
/// You can add it like this:
/// ```rs
/// ui.add(
///     egui_propertytree::PropertyTreeMut::new(&mut value)  // where value implements [`PropertyDisplay`]
/// );
/// ```
/// 
/// This functions very similar to [`PropertyTree`] so you should check the documentation for that if you want
/// more precise details.
pub struct PropertyTreeMut<'target, 'settings, T: PropertyDisplay> {
    target: &'target mut T,
    settings: Rc<dyn PropertyTreeSettingProvider + 'settings>,
}

impl <'target, 'settings, T: PropertyDisplay> PropertyTreeMut<'target, 'settings, T> {
    pub fn new(target: &'target mut T) -> Self {
        Self {
            target,
            settings: Rc::new(PropertyTreeSettings::default()),
        }
    }

    pub fn with_settings<S: PropertyTreeSettingProvider + 'settings>(mut self, settings: S) -> Self {
        self.settings = Rc::new(settings);
        self
    }
}

impl<'target, 'settings, T: PropertyDisplay> egui::Widget for PropertyTreeMut<'target, 'settings, T> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        self.target.expanded_ui_mut(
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
