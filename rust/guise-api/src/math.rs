pub use glam::{Vec3, vec3};

use crate::bindings::guise::api::math::Vec3 as WitVec3;

impl From<WitVec3> for Vec3 {
    #[inline]
    fn from(vector: WitVec3) -> Self {
        vec3(vector.x, vector.y, vector.z)
    }
}

impl From<Vec3> for WitVec3 {
    #[inline]
    fn from(vector: Vec3) -> Self {
        WitVec3 { x: vector.x, y: vector.y, z: vector.z }
    }
}

pub trait OptionalVec3 {
    fn into_optional(self) -> Option<Vec3>;
}

impl OptionalVec3 for Vec3 {
    #[inline]
    fn into_optional(self) -> Option<Vec3> {
        Some(self)
    }
}

impl OptionalVec3 for Option<Vec3> {
    #[inline]
    fn into_optional(self) -> Option<Vec3> {
        self
    }
}

impl OptionalVec3 for (f32, f32, f32) {
    #[inline]
    fn into_optional(self) -> Option<Vec3> {
        Some(self.into())
    }
}
