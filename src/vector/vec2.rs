use super::Vec2;
use std::ops::{Add, AddAssign, Sub, SubAssign};

impl Vec2  {
    /// Creates new Vec3.
    pub fn new(x:f32,y:f32) -> Self {
        Self {x,y}
    }

    /// Scales Vec3 by scalar.
    pub fn scale(&mut self, n: f32) {
        self.x *= n;
        self.y *= n;
    }

    /// Magnitude of Vec3
    pub fn magnitude(&self) -> f32 {
        (self.x*self.x + self.y*self.y).sqrt()
    }

    /// Creates a new normalized Vec3
    pub fn normalized(&self) -> Self {
        let m = self.magnitude();
        Self {
            x: self.x / m,
            y: self.y / m
        }
    }

    /// Dot product with another Vec3
    pub fn dot(&self, rhs: &Self) -> f32 {
        self.x*rhs.x + self.y*rhs.y 
    }
}

// traits to make using vectors easy

impl Add for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y
        }
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Sub for Vec2 {
    type Output = Vec2;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y
        }
    }
}

impl SubAssign for Vec2 {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}
