use crate::{
    bindings::guise::api::vanilla_model::{self as raw}
};

pub use crate::bindings::guise::api::vanilla_model::PartTypes;

use pastey::paste;

pub struct VanillaPart(raw::VanillaPart);

impl VanillaPart {
    /// Sets the visibility of this vanilla part.
    ///
    /// Both `None` and `true` mean the part is visible, only `false` makes the part invisible.
    pub fn set_visible(&self, visible: impl Into<Option<bool>>) -> &VanillaPart {
        self.0.set_visible(visible.into());
        self
    }

    /// *Alias of `VanillaPart.set_visible()`*
    /// 
    /// Sets the visibility of this vanilla part.
    ///
    /// Both `None` and `true` mean the part is visible, only `false` makes the part invisible.
    pub fn visible(&self, visible: impl Into<Option<bool>>) -> &VanillaPart {
        self.set_visible(visible)
    }
}

pub fn get(type_: PartTypes) -> VanillaPart {
    VanillaPart(raw::get(type_))
}

macro_rules! part_getters {
    ($($variant:ident),* $(,)?) => {
        paste! {
            $(
                pub fn [<$variant:snake>]() -> VanillaPart {
                    get(PartTypes::$variant)
                }
            )*
        }
        const _: fn(PartTypes) = |part| match part {
            $(PartTypes::$variant => {},)*
        };
    };
}

part_getters! {
    All, Player, InnerLayer, OuterLayer, Head, Body, LeftArm, RightArm, LeftLeg, RightLeg, Hat, 
    Jacket, LeftSleeve, RightSleeve, LeftPants, RightPants, Cape, Armor, Helmet, HelmetItem, 
    HelmetHead, HelmetHat, Chestplate, ChestplateBody, ChestplateLeftArm, ChestplateRightArm, 
    Leggings, LeggingsBody, LeggingsLeftLeg, LeggingsRightLeg, Boots, BootsLeftLeg, BootsRightLeg, 
    Elytra, LeftElytra, RightElytra, RightItem
}
