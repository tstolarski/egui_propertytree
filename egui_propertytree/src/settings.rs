
pub trait PropertyTreeSettings {
    fn default_open_depth(&self) -> u32;
}

/// Default implementation of PropertyTreeSettings
pub struct DefaultPropertyTreeSettings;

impl PropertyTreeSettings for DefaultPropertyTreeSettings {
    fn default_open_depth(&self) -> u32 {
        3
    }
}
