
#[derive(egui_propertytree::PropertyDisplay)]
pub struct ExampleNamedStruct {
    pub public_field: f32,
    private_field: f32,
    
    pub max_i64: i64,

}

impl Default for ExampleNamedStruct {
    fn default() -> Self {
        Self {
            public_field: 1.0,
            private_field: 2.0,
            max_i64: i64::MAX,
        }
    }
}
