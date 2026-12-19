pub use crate::bindings::guise::api::vanilla_model::PartTypes;
use crate::bindings::guise::api::vanilla_model::{self as raw};
use crate::math::{OptionalVec3, Vec3};
use core::cell::OnceCell;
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

    #[inline]
    pub fn get_visible(&self) -> impl Into<Option<bool>> {
       self.0.get_visible()
    }

    #[inline]
    pub fn get_origin_visible(&self) -> bool {
       self.0.get_origin_visible()
    }

    pub fn set_pos(&self, pos: impl OptionalVec3) -> &VanillaPart {
        self.0.set_pos(pos.into_optional().map(Into::into));
        self
    }

    #[inline]
    pub fn get_pos(&self) -> Option<Vec3> {
        self.0.get_pos().map(Into::into)
    }

    pub fn pos(&self, pos: impl OptionalVec3) -> &VanillaPart {
        self.set_pos(pos)
    }

    pub fn set_rot(&self, rot: impl OptionalVec3) -> &VanillaPart {
        self.0.set_rot(rot.into_optional().map(Into::into));
        self
    }

    #[inline]
    pub fn get_rot(&self) -> Option<Vec3> {
        self.0.get_rot().map(Into::into)
    }

    pub fn rot(&self, rot: impl OptionalVec3) -> &VanillaPart {
        self.set_rot(rot)
    }

    pub fn set_scale(&self, scale: impl OptionalVec3) -> &VanillaPart {
        self.0.set_scale(scale.into_optional().map(Into::into));
        self
    }

    #[inline]
    pub fn get_scale(&self) -> Option<Vec3> {
        self.0.get_scale().map(Into::into)
    }

    pub fn scale(&self, scale: impl OptionalVec3) -> &VanillaPart {
        self.set_scale(scale)
    }
}

struct PartCache([OnceCell<VanillaPart>; PART_COUNT]);

unsafe impl Sync for PartCache {}

static PARTS: PartCache = PartCache([const { OnceCell::new() }; PART_COUNT]);

pub fn get(type_: PartTypes) -> &'static VanillaPart {
    PARTS.0[type_ as usize].get_or_init(|| VanillaPart(raw::get(type_)))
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
