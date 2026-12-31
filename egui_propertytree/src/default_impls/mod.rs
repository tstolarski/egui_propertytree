
mod stdlib;

#[cfg(feature = "default_impls_egui")]
mod egui;
#[cfg(feature = "serde_json")]
mod serde_json;

/// Implements PropertyDisplay for some 'static and non-generic type similar to as if it were a Map.
macro_rules! simple_field_impl {
    ($type_path:ty, $name:literal, $($field:ident),+) => {
        impl crate::PropertyDisplay for $type_path {
            fn type_name() -> std::borrow::Cow<'static, str> {
                Cow::Borrowed(stringify!($name))
            }

            fn accessory_text(&self) -> std::borrow::Cow<'static, str> {
                Cow::Borrowed(stringify!($name))
            }

            fn expanded_ui(&self, context: &crate::field::FieldContext, ui: &mut egui::Ui) -> egui::Response {
                ui.vertical(|ui| {
                    $(
                        self.$field.field_ui(&crate::field::FieldContext {
                            name: Cow::Borrowed(stringify!($field)),
                            kind: crate::field::FieldKind::PublicGeneral,
                            depth: context.depth.saturating_add(1),
                            settings: context.settings.clone(),
                        }, ui);
                    )+
                }).response
            }

            fn expanded_ui_mut(&mut self, context: &crate::field::FieldContext, ui: &mut egui::Ui) -> egui::Response {
                ui.vertical(|ui| {
                    $(
                        self.$field.field_ui_mut(&crate::field::FieldContext {
                            name: Cow::Borrowed(stringify!($field)),
                            kind: crate::field::FieldKind::PublicGeneral,
                            depth: context.depth.saturating_add(1),
                            settings: context.settings.clone(),
                        }, ui);
                    )+
                }).response
            }
        }
    }
}

/// Same as [`simple_field_impl`], but includes the fields in the accessory and doesn't allow expanding except when mut.
macro_rules! simple_field_impl_accessory {
    ($type_path:ty, $name:literal, $first_field:ident, $($field:ident),+) => {
        impl crate::PropertyDisplay for $type_path {
            fn type_name() -> std::borrow::Cow<'static, str> {
                Cow::Borrowed(stringify!($name))
            }

            fn accessory_text(&self) -> std::borrow::Cow<'static, str> {
                Cow::Owned(format!(
                    concat!(
                        stringify!($name),
                        "(",
                        stringify!($first_field), "={}"
                        $(, ", ", stringify!($field), "={}")*,
                        ")"
                    ),
                    self.$first_field, $(self.$field),+
                ))
            }

            fn is_expandable(&self) -> bool {
                false
            }

            fn is_expandable_mut(&self) -> bool {
                true
            }

            fn expanded_ui(&self, context: &crate::field::FieldContext, ui: &mut egui::Ui) -> egui::Response {
                ui.vertical(|ui| {
                    self.$first_field.field_ui(&crate::field::FieldContext {
                        name: Cow::Borrowed(stringify!($first_field)),
                        kind: crate::field::FieldKind::PublicGeneral,
                        depth: context.depth.saturating_add(1),
                        settings: context.settings.clone(),
                    }, ui);
                    $(
                        self.$field.field_ui(&crate::field::FieldContext {
                            name: Cow::Borrowed(stringify!($field)),
                            kind: crate::field::FieldKind::PublicGeneral,
                            depth: context.depth.saturating_add(1),
                            settings: context.settings.clone(),
                        }, ui);
                    )+
                }).response
            }

            fn expanded_ui_mut(&mut self, context: &crate::field::FieldContext, ui: &mut egui::Ui) -> egui::Response {
                ui.vertical(|ui| {
                    self.$first_field.field_ui_mut(&crate::field::FieldContext {
                        name: Cow::Borrowed(stringify!($first_field)),
                        kind: crate::field::FieldKind::PublicGeneral,
                        depth: context.depth.saturating_add(1),
                        settings: context.settings.clone(),
                    }, ui);
                    $(
                        self.$field.field_ui_mut(&crate::field::FieldContext {
                            name: Cow::Borrowed(stringify!($field)),
                            kind: crate::field::FieldKind::PublicGeneral,
                            depth: context.depth.saturating_add(1),
                            settings: context.settings.clone(),
                        }, ui);
                    )+
                }).response
            }
        }
    }
}

/// Same as [`simple_field_impl_accessory_renamed`], but allows you to rename how a field appears
/// 
/// The format is:
/// simple_field_impl_accessory_renamed!(
///     path::to::Type,
///     "HowTheTypeShouldBeNamedInTheUI",
///     [ <whatever is used to index the field> ] = ( "new field name", "{:format_specifier_for_the_field_in_accessory}" ),
///     [ <whatever is used to index the field> ] = ( "new field name", "{:format_specifier_for_the_field_in_accessory}" ),
/// );
/// 
/// For instance, to show self.size[0] as "width" and self.size[1] as "height" with specifier "{:.3}" for the accessory:
/// simple_field_impl_accessory_renamed!(
///     something::Object,
///     "Object",
///     [ size[0] ] = ( "width", "{:.3}" ),
///     [ size[1] ] = ( "height", "{:.3}" ),
/// );
macro_rules! simple_field_impl_accessory_renamed {
    ($type_path:ty, $name:literal, [$($first_field:tt)*] = ($first_field_name:literal, $first_field_format:literal), $([$($field:tt)*] = ($field_name:literal, $field_format:literal)),+) => {
        impl crate::PropertyDisplay for $type_path {
            fn type_name() -> std::borrow::Cow<'static, str> {
                Cow::Borrowed(stringify!($name))
            }

            fn accessory_text(&self) -> std::borrow::Cow<'static, str> {
                Cow::Owned(format!(
                    concat!(
                        stringify!($name),
                        "(",
                        $first_field_name, "=", $first_field_format
                        $(, ", ", $field_name, "=", $field_format)*,
                        ")"
                    ),
                    self.$($first_field)*, $(self.$($field)*),+
                ))
            }

            fn is_expandable(&self) -> bool {
                false
            }

            fn is_expandable_mut(&self) -> bool {
                true
            }

            fn expanded_ui(&self, context: &crate::field::FieldContext, ui: &mut egui::Ui) -> egui::Response {
                ui.vertical(|ui| {
                    self.$($first_field)*.field_ui(&crate::field::FieldContext {
                        name: Cow::Borrowed($first_field_name),
                        kind: crate::field::FieldKind::PublicGeneral,
                        depth: context.depth.saturating_add(1),
                        settings: context.settings.clone(),
                    }, ui);
                    $(
                        self.$($field)*.field_ui(&crate::field::FieldContext {
                            name: Cow::Borrowed($field_name),
                            kind: crate::field::FieldKind::PublicGeneral,
                            depth: context.depth.saturating_add(1),
                            settings: context.settings.clone(),
                        }, ui);
                    )+
                }).response
            }

            fn expanded_ui_mut(&mut self, context: &crate::field::FieldContext, ui: &mut egui::Ui) -> egui::Response {
                ui.vertical(|ui| {
                    self.$($first_field)*.field_ui_mut(&crate::field::FieldContext {
                        name: Cow::Borrowed($first_field_name),
                        kind: crate::field::FieldKind::PublicGeneral,
                        depth: context.depth.saturating_add(1),
                        settings: context.settings.clone(),
                    }, ui);
                    $(
                        self.$($field)*.field_ui_mut(&crate::field::FieldContext {
                            name: Cow::Borrowed($field_name),
                            kind: crate::field::FieldKind::PublicGeneral,
                            depth: context.depth.saturating_add(1),
                            settings: context.settings.clone(),
                        }, ui);
                    )+
                }).response
            }
        }
    }
}

/// Implements PropertyDisplay for a unit enum that supports ui.selectable_value(), i.e. it needs PartialEq
macro_rules! simple_field_unit_enum {
    ($type_path:ty, $name:literal, $($variant:ident),+) => {
        impl crate::PropertyDisplay for $type_path {
            fn type_name() -> std::borrow::Cow<'static, str> {
                Cow::Borrowed(stringify!($name))
            }

            fn accessory_text(&self) -> std::borrow::Cow<'static, str> {
                match self {
                    $(
                        Self::$variant => Cow::Borrowed(stringify!(concat!($name, "::", $variant))),
                    )+
                }
            }

            fn expanded_ui(&self, _context: &crate::field::FieldContext, ui: &mut egui::Ui) -> egui::Response {
                ui.label(match self {
                    $(
                        Self::$variant => stringify!($variant),
                    )+
                })
            }

            fn expanded_ui_mut(&mut self, _context: &crate::field::FieldContext, ui: &mut egui::Ui) -> egui::Response {
                egui::ComboBox::from_label("")
                    .selected_text(match self {
                        $(
                            Self::$variant => stringify!($variant),
                        )+
                    })
                    .show_ui(ui, |ui| {
                        $(
                            ui.selectable_value(self, Self::$variant, stringify!($variant));
                        )+
                    }).response
            }
        }
    }
}

pub(crate) use simple_field_impl;
pub(crate) use simple_field_impl_accessory;
pub(crate) use simple_field_impl_accessory_renamed;
pub(crate) use simple_field_unit_enum;
