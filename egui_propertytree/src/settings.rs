
/// Trait that allows surfacing settings that fields can read.
/// 
/// You can use a struct that implements this trait with
/// [`egui_propertytree::PropertyTree::with_settings`] to have more control over
/// how fields are drawn.
/// 
/// If you just want a default implementation, use [`DefaultPropertyTreeSettings`].
pub trait PropertyTreeSettings {
    /// What depth at which the tree should start with its branches expanded.
    /// 
    /// Beyond this depth, any further branches are closed by default.
    fn default_open_depth(&self) -> u32;
}

/// Default implementation of PropertyTreeSettings
pub struct DefaultPropertyTreeSettings;

impl PropertyTreeSettings for DefaultPropertyTreeSettings {
    fn default_open_depth(&self) -> u32 {
        3
    }
}
