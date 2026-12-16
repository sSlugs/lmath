use super::Vec4;
use std::ops::{Add, AddAssign, Sub, SubAssign};

impl Vec4  {
    /// Creates new Vec4.
    pub fn new(r:f32,i:f32,j:f32,k:f32) -> Self {
        Self {r,i,j,k}
    }

    /// Scales Vec4 by scalar.
    pub fn scale(&mut self, n: f32) {
        self.r *= n;
        self.i *= n;
        self.j *= n;
        self.k *= n;
    }

    /// Magnitude of Vec4
    pub fn magnitude(&self) -> f32 {
        (self.r*self.r + self.i*self.i + self.j*self.j + self.k*self.k).sqrt()
    }

    /// Creates a new normalized Vec4
    pub fn normalized(&self) -> Self {
        let m = self.magnitude();
        Self {
            r: self.r / m,
            i: self.i / m,
            j: self.j / m,
            k: self.k / m
        }
    }

    /// Dot product with another Vec4
    pub fn dot(&self, rhs: &Self) -> f32 {
        self.r*rhs.r + self.i*rhs.i + self.j*rhs.j + self.k*rhs.k
    }
}

// traits to make using vectors easy

impl Add for Vec4 {
    type Output = Vec4;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            r: self.r + rhs.r,
            i: self.i + rhs.i,
            j: self.j + rhs.j,
            k: self.k + rhs.k
        }
    }
}

impl AddAssign for Vec4 {
    fn add_assign(&mut self, rhs: Self) {
        self.r += rhs.r;
        self.i += rhs.i;
        self.j += rhs.j;
        self.k += rhs.k;
    }
}

impl Sub for Vec4 {
    type Output = Vec4;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            r: self.r - rhs.r,
            i: self.i - rhs.i,
            j: self.j - rhs.j,
            k: self.k - rhs.k
        }
    }
}

impl SubAssign for Vec4 {
    fn sub_assign(&mut self, rhs: Self) {
        self.r -= rhs.r;
        self.j -= rhs.i;
        self.k -= rhs.j;
        self.k -= rhs.k;
    }
}
