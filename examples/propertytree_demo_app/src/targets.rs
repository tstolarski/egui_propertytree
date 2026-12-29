
#[derive(egui_propertytree::PropertyDisplay)]
pub struct ExampleStructure {
    pub public_field: f32,
    private_field: f32,
    
    pub max_i64: i64,

}

impl Default for ExampleStructure {
    fn default() -> Self {
        Self {
            public_field: 1.0,
            private_field: 2.0,
            max_i64: i64::MAX,
        }
    }
}
