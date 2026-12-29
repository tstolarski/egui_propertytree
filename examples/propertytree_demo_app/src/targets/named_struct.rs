//! Example of a struct with named fields, with `PropertyDisplay` implemented using the derive macro.
//! 
//! To show the struct in a property tree, pass a reference to [`egui_propertytree::PropertyTree::new`]:
//! ```rs
//! ui.add(
//!     egui_propertytree::PropertyTree::new(
//!         &ExampleNamedStruct::default()
//!     )
//! );
//! ```
//! 
//! This example can't be edited within the demo application, it is for illustrative purposes only!
//! You can select the "JSON" option at the top to see how your own structures might look.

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
