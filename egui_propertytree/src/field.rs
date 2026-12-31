use std::borrow::Cow;
use std::rc::Rc;

use crate::settings::PropertyTreeSettingProvider;

/// Kinds of fields in PropertyTree.
/// 
/// This is mainly used to determine what icon goes with the field.
#[derive(Debug)]
#[derive(Clone, Copy)]
#[derive(PartialEq, Eq)]
pub enum FieldKind {
    /// General field marked as `pub`.
    PublicGeneral,
    /// General field marked as restricted, e.g. `pub(crate)` or `pub(super)`.
    RestrictedGeneral,
    /// General field marked as private.
    PrivateGeneral,
}

/// Context that fields can use when determining how to draw themselves.
/// 
/// If you create a custom implementation of [`crate::settings::PropertyTreeSettings`],
/// you can make your own dynamic settings configuration.
pub struct FieldContext<'name, 'settings> {
    pub name: Cow<'name, str>,
    pub kind: FieldKind,
    pub depth: u32,
    pub settings: Rc<dyn PropertyTreeSettingProvider + 'settings>,
}
