
pub mod complex;
pub mod named_struct;
pub mod struct_enum;
pub mod tuple_enum;
pub mod unit_enum;
pub mod unit_struct;
pub mod unnamed_struct;


#[derive(PartialEq, Eq)]
#[derive(Clone, Copy)]
#[derive(Default)]
pub enum Target {
    #[default]
    Complex,
    NamedStruct,
    UnnamedStruct,
    UnitStruct,
    StructEnum,
    TupleEnum,
    UnitEnum,
    Json,
}

impl Target {
    pub fn all() -> &'static [Target] {
        &[
            Self::Complex,
            Self::NamedStruct,
            Self::UnnamedStruct,
            Self::UnitStruct,
            Self::StructEnum,
            Self::TupleEnum,
            Self::UnitEnum,
            Self::Json,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Complex => "Complex",
            Self::NamedStruct => "Struct with named fields",
            Self::UnnamedStruct => "Struct with unnamed fields",
            Self::UnitStruct => "Unit struct",
            Self::StructEnum => "Enum with struct variants",
            Self::TupleEnum => "Enum with tuple variants",
            Self::UnitEnum => "Enum with unit variants",
            Self::Json => "JSON (editable)",
        }
    }

    pub fn editable(&self) -> bool {
        match self {
            Self::Json => true,
            _ => false,
        }
    }
}

pub struct TargetSelector {
    pub current_target: Target,
    pub json_text: String,
}

impl Default for TargetSelector {
    fn default() -> Self {
        Self {
            current_target: Target::default(),
            json_text: include_str!("./serde_json.jsonc").to_owned(),
        }
    }
}

impl TargetSelector {
    pub fn selector_ui(&mut self, ui: &mut egui::Ui) {
        egui::ComboBox::from_label("Demo")
            .selected_text(self.current_target.label())
            .show_ui(ui, |ui| {
                for value in Target::all() {
                    ui.selectable_value(&mut self.current_target, *value, value.label());
                }
            });
    }

    pub fn text_ui(&mut self, ui: &mut egui::Ui) {
        match self.current_target {
            Target::Complex => {
                display_code(ui, include_str!("./complex.rs"), "rs");
            },
            Target::NamedStruct => {
                display_code(ui, include_str!("./named_struct.rs"), "rs");
            },
            Target::UnnamedStruct => {
                display_code(ui, include_str!("./unnamed_struct.rs"), "rs");
            },
            Target::UnitStruct => {
                display_code(ui, include_str!("./unit_struct.rs"), "rs");
            },
            Target::StructEnum => {
                display_code(ui, include_str!("./struct_enum.rs"), "rs");
            },
            Target::TupleEnum => {
                display_code(ui, include_str!("./tuple_enum.rs"), "rs");
            },
            Target::UnitEnum => {
                display_code(ui, include_str!("./unit_enum.rs"), "rs");
            },
            Target::Json => {
                display_code_mut(ui, &mut self.json_text, "json");
            },
        }
    }

    pub fn display_ui(&mut self, ui: &mut egui::Ui) {
        match self.current_target {
            Target::Complex => {
                ui.add(
                    egui_propertytree::PropertyTree::new(
                        &*complex::EXAMPLE_TOWN
                    )
                );
            },
            Target::NamedStruct => {
                ui.add(
                    egui_propertytree::PropertyTree::new(
                        &named_struct::ExampleNamedStruct::default()
                    )
                );
            },
            Target::UnnamedStruct => {
                ui.add(
                    egui_propertytree::PropertyTree::new(
                        &unnamed_struct::ExampleUnnamedStruct::default()
                    )
                );
            },
            Target::UnitStruct => {
                ui.add(
                    egui_propertytree::PropertyTree::new(
                        &unit_struct::ExampleUnitStruct::default()
                    )
                );
            },
            Target::StructEnum => {
                ui.add(
                    egui_propertytree::PropertyTree::new(
                        &struct_enum::ExampleStructEnum::default()
                    )
                );
            },
            Target::TupleEnum => {
                ui.add(
                    egui_propertytree::PropertyTree::new(
                        &tuple_enum::ExampleTupleEnum::default()
                    )
                );
            },
            Target::UnitEnum => {
                ui.add(
                    egui_propertytree::PropertyTree::new(
                        &unit_enum::ExampleUnitEnum::default()
                    )
                );
            },
            Target::Json => {
                match serde_json::from_reader::<_, serde_json::Value>(json_comments::StripComments::new(self.json_text.as_bytes())) {
                    Ok(value) => {
                        ui.add(
                            egui_propertytree::PropertyTree::new(
                                &value
                            )
                        );
                    },
                    Err(error) => {
                        ui.label(format!("Error during deserialization: {error}"));
                    },
                }
            },
        }
    }
}

fn display_code(ui: &mut egui::Ui, code: &str, language: &str) -> egui::Response {
    let code_theme = egui_extras::syntax_highlighting::CodeTheme::from_memory(ui.ctx(), ui.style());

    egui::ScrollArea::vertical().show(ui, |ui| {
        egui_extras::syntax_highlighting::code_view_ui(ui, &code_theme, code, language)
    }).inner
}

fn display_code_mut(ui: &mut egui::Ui, code: &mut String, language: &str) -> egui::Response {
    let code_theme = egui_extras::syntax_highlighting::CodeTheme::from_memory(ui.ctx(), ui.style());

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add(
            egui::TextEdit::multiline(code)
                .font(egui::TextStyle::Monospace)
                .code_editor()
                .desired_width(f32::INFINITY)
                .layouter(&mut |ui: &egui::Ui, string: &str, wrap_width: f32| {
                    let mut layout_job = egui_extras::syntax_highlighting::highlight(
                        ui.ctx(),
                        ui.style(),
                        &code_theme,
                        string,
                        language
                    );
                    layout_job.wrap.max_width = wrap_width;

                    ui.fonts(|f| f.layout_job(layout_job))
                })
        )
    }).inner
}
