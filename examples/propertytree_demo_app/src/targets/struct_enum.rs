//! Example of a struct with named fields, with `PropertyDisplay` implemented using the derive macro.
//! 
//! To show the struct in a property tree, pass a reference to [`egui_propertytree::PropertyTree::new`]:
//! ```rs
//! ui.add(
//!     egui_propertytree::PropertyTree::new(
//!         &ExampleStructEnum::default()
//!     )
//! );
//! ```
//! 
//! This example can't be edited within the demo application, it is for illustrative purposes only!
//! You can select the "JSON" option at the top to see how your own structures might look.

#[derive(egui_propertytree::PropertyDisplay)]
pub enum ExampleStructEnum {
    One {
        a: f32,
        b: u32,
    },
    Two {
        c: f64,
        d: u64,
    },
}

impl Default for ExampleStructEnum {
    fn default() -> Self {
        Self::One {
            a: 1.0,
            b: 2,
        }
    }
}
