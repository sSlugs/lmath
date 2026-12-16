pub mod vec2;
pub mod vec3;
pub mod vec4;
pub mod vecd;

pub struct Vec2 {
    pub x: f32,
    pub y: f32
}

pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32
}

pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub i: f32,
}

pub struct VecD {
    pub len: usize,
    values: Vec<f32>
}
