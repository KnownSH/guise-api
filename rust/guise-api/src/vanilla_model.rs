use crate::bindings::guise::api::vanilla_model as raw;

pub struct VanillaPart(raw::VanillaPart);

impl VanillaPart {
    /// Sets the visibility of this vanilla part.
    /// 
    /// Both `None` and `true` mean the part is visible, only `false` makes the part invisible.
    pub fn set_visible(&self, visible: impl Into<Option<bool>>) {
        self.0.set_visible(visible.into());
    }
}

pub fn player() -> VanillaPart {
    VanillaPart(raw::player())
}