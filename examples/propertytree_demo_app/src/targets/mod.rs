
pub mod complex;
pub mod egui_types;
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
    EguiTypes,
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
            Self::EguiTypes,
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
            Self::EguiTypes => "egui types",
            Self::Json => "JSON (editable)",
        }
    }

    pub fn editable(&self) -> bool {
        matches!(self, Self::Json)
    }
}

pub struct TargetStates {
    pub mutable: bool,

    pub complex: complex::Town,
    pub named_struct: named_struct::ExampleNamedStruct,
    pub unnamed_struct: unnamed_struct::ExampleUnnamedStruct,
    pub unit_struct: unit_struct::ExampleUnitStruct,
    pub struct_enum: struct_enum::ExampleStructEnum,
    pub tuple_enum: tuple_enum::ExampleTupleEnum,
    pub unit_enum: unit_enum::ExampleUnitEnum,
    pub egui_types: egui_types::ExampleEguiTypes,

    pub json_text: String,
}

impl Default for TargetStates {
    fn default() -> Self {
        Self {
            mutable: false,

            complex: complex::create(),
            named_struct: named_struct::create(),
            unnamed_struct: unnamed_struct::create(),
            unit_struct: unit_struct::create(),
            struct_enum: struct_enum::create(),
            tuple_enum: tuple_enum::create(),
            unit_enum: unit_enum::create(),
            egui_types: egui_types::create(),

            json_text: include_str!("./serde_json.jsonc").to_owned(),
        }
    }
}

#[derive(Default)]
pub struct TargetSelector {
    pub current_target: Target,
    pub states: TargetStates,
}


impl TargetSelector {
    pub fn selector_ui(&mut self, ui: &mut egui::Ui) {
        ui.label("Demo: ");

        egui::ComboBox::from_label("")
            .selected_text(self.current_target.label())
            .show_ui(ui, |ui| {
                for value in Target::all() {
                    ui.selectable_value(&mut self.current_target, *value, value.label());
                }
            });

        ui.separator();

        ui.checkbox(&mut self.states.mutable, "Mutable");

        ui.separator();

        if ui.button("Reset states").clicked() {
            self.states = TargetStates::default();
        }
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
            Target::EguiTypes => {
                display_code(ui, include_str!("./egui_types.rs"), "rs");
            },
            Target::Json => {
                display_code_mut(ui, &mut self.states.json_text, "json");
            },
        }
    }

    pub fn display_ui(&mut self, ui: &mut egui::Ui) {
        match self.current_target {
            Target::Complex => {
                if self.states.mutable {
                    complex::display_mut(ui, &mut self.states.complex);
                } else {
                    complex::display(ui, &self.states.complex);
                }
            },
            Target::NamedStruct => {
                if self.states.mutable {
                    named_struct::display_mut(ui, &mut self.states.named_struct);
                } else {
                    named_struct::display(ui, &self.states.named_struct);
                }
            },
            Target::UnnamedStruct => {
                if self.states.mutable {
                    unnamed_struct::display_mut(ui, &mut self.states.unnamed_struct);
                } else {
                    unnamed_struct::display(ui, &self.states.unnamed_struct);
                }
            },
            Target::UnitStruct => {
                if self.states.mutable {
                    unit_struct::display_mut(ui, &mut self.states.unit_struct);
                } else {
                    unit_struct::display(ui, &self.states.unit_struct);
                }
            },
            Target::StructEnum => {
                if self.states.mutable {
                    struct_enum::display_mut(ui, &mut self.states.struct_enum);
                } else {
                    struct_enum::display(ui, &self.states.struct_enum);
                }
            },
            Target::TupleEnum => {
                if self.states.mutable {
                    tuple_enum::display_mut(ui, &mut self.states.tuple_enum);
                } else {
                    tuple_enum::display(ui, &self.states.tuple_enum);
                }
            },
            Target::UnitEnum => {
                if self.states.mutable {
                    unit_enum::display_mut(ui, &mut self.states.unit_enum);
                } else {
                    unit_enum::display(ui, &self.states.unit_enum);
                }
            },
            Target::EguiTypes => {
                if self.states.mutable {
                    egui_types::display_mut(ui, &mut self.states.egui_types);
                } else {
                    egui_types::display(ui, &self.states.egui_types);
                }
            },
            Target::Json => {
                match serde_json::from_reader::<_, serde_json::Value>(json_comments::StripComments::new(self.states.json_text.as_bytes())) {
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
