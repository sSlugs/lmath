pub mod vec2;
pub mod vec3;
pub mod vec4;
pub mod vecd;

/// Vec2, 2d vector primitive
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32
}

/// Vec3, 3d vector primitive
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32
}

/// Vec4, 4d vector primitive / quaternion
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Vec4 {
    pub r: f32,
    pub i: f32,
    pub j: f32,
    pub k: f32,
}

/// VecD, dynamic vector that can support arbitrary dimenions.
/// When doing certain vector arithmetic if the lengths of both VecDs do not match program will panic
#[derive(Clone, PartialEq, Debug)]
pub struct VecD {
    pub len: usize,
    values: Vec<f32>
}

/// Quaternion alias for 4d vector
type Quaternion = Vec4;
