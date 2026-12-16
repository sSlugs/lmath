use super::Vec3;
use std::ops::{Add, AddAssign, Sub, SubAssign};

impl Vec3  {
    /// Creates new Vec3.
    pub fn new(x:f32,y:f32,z:f32) -> Self {
        Self {x,y,z}
    }

    /// Scales Vec3 by scalar.
    pub fn scale(&mut self, n: f32) {
        self.x *= n;
        self.y *= n;
        self.z *= n;
    }

    /// Magnitude of Vec3
    pub fn magnitude(&self) -> f32 {
        (self.x*self.x + self.y*self.y + self.z*self.z).sqrt()
    }

    /// Creates a new normalized Vec3
    pub fn normalized(&self) -> Self {
        let m = self.magnitude();
        Self {
            x: self.x / m,
            y: self.y / m,
            z: self.z / m
        }
    }

    /// Dot product with another Vec3
    pub fn dot(&self, rhs: &Self) -> f32 {
        self.x*rhs.x + self.y*rhs.y + self.z*rhs.z
    }
}

// traits to make using vectors easy

impl Add for Vec3 {
    type Output = Vec3;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z
        }
    }
}

impl AddAssign for Vec3 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl Sub for Vec3 {
    type Output = Vec3;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z
        }
    }
}

impl SubAssign for Vec3 {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
    }
}
