#[derive(egui_propertytree::PropertyDisplay)]
pub struct ExampleUnnamedStruct (
    pub f32,
    u32
);

impl Default for ExampleUnnamedStruct {
    fn default() -> Self {
        Self (
            3.0, u32::MAX
        )
    }
}
