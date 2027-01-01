pub use crate::bindings::guise::api::vanilla_model::PartTypes;

use crate::bindings::guise::api::vanilla_model::{self as raw};
use crate::cache::SlotArray;
use crate::math::{OptionalVec3, Vec3};
use pastey::paste;

pub struct VanillaPart(raw::VanillaPart);

// A lot of vanilla props follow the exact same layout sob.
// Called a tiddlywink cause the word came to mind as i was writing thos.
macro_rules! vec3_tiddlywink {
    ($($name:ident = $desc:literal),* $(,)?) => {
        paste! {
            $(
                #[doc = concat!("Sets the ", $desc, " of this vanilla part.")]
                #[doc = ""]
                #[doc = "Passing 'None' removes the value. Chainable."]
                #[inline]
                pub fn [<set_ $name>](&self, $name: impl OptionalVec3) -> &Self {
                    self.0.[<set_ $name>]($name.into_optional().map(Into::into));
                    self
                }

                #[doc = concat!("Returns the ", $desc, " of this vanilla part, if set.")]
                #[inline]
                pub fn [<get_ $name>](&self) -> Option<Vec3> {
                    self.0.[<get_ $name>]().map(Into::into)
                }

                #[doc = concat!("Sets the ", $desc, " of this vanilla part.")]
                #[doc = ""]
                #[doc = concat!("Alias of [`VanillaPart::set_", stringify!($name), "`].")]
                #[inline]
                pub fn $name(&self, $name: impl OptionalVec3) -> &Self {
                    self.[<set_ $name>]($name)
                }
            )*
        }
    };
}

impl VanillaPart {
    /// Sets the visibility of this vanilla part.
    ///
    /// Both `None` and `true` mean the part is visible, only `false` makes the part invisible.
    /// Chainable.
    #[inline]
    pub fn set_visible(&self, visible: impl Into<Option<bool>>) -> &Self {
        self.0.set_visible(visible.into());
        self
    }

    /// Sets the visibility of this vanilla part.
    ///
    /// Alias of [VanillaPart::set_visible()].
    #[inline]
    pub fn visible(&self, visible: impl Into<Option<bool>>) -> &Self {
        self.set_visible(visible)
    }

    /// Gets if this vanilla part is visible.
    #[inline]
    pub fn get_visible(&self) -> Option<bool> {
        self.0.get_visible()
    }

    /// Gets whether Minecraft has set this vanilla part as visible or not.
    #[inline]
    pub fn get_origin_visible(&self) -> bool {
        self.0.get_origin_visible()
    }

    /// Gets the position Minecraft has given this vanilla part, if it has one.
    #[inline]
    pub fn get_origin_pos(&self) -> Option<Vec3> {
        self.0.get_origin_pos().map(Into::into)
    }

    /// Gets the rotation Minecraft has given this vanilla part, if it has one.
    #[inline]
    pub fn get_origin_rot(&self) -> Option<Vec3> {
        self.0.get_origin_rot().map(Into::into)
    }

    vec3_tiddlywink! {
        pos = "position",
        rot = "rotation",
        scale = "scale",
        group_scale = "group scale",
        group_scale_anchor = "group scale anchor",
        offset_rot = "offset rotation",
        offset_scale = "offset scale",
    }
}

static PARTS: SlotArray<VanillaPart, PART_COUNT> = SlotArray::new();

pub fn get(part: PartTypes) -> &'static VanillaPart {
    PARTS.get_or_init(part as usize, || VanillaPart(raw::get(part)))
}

macro_rules! part_getters {
    ($($variant:ident),* $(,)?) => {
        paste! {
            $(
                pub fn [<$variant:snake>]() -> &'static VanillaPart {
                    get(PartTypes::$variant)
                }
            )*
        }
        const PART_COUNT: usize = [$(PartTypes::$variant),*].len();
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
