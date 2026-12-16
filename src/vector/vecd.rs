use super::VecD;
use std::ops::{
    Index, IndexMut,
    Add, AddAssign, Sub, SubAssign
};

impl VecD  {
    /// Creates new VecD from slice reference.
    pub fn new(slice: &[f32]) -> Self {
        let len = slice.len();
        let values: Vec<f32> = Vec::from(slice);

        Self { len, values }
    }
    
    /// creates new n dimension VecD filled with zeros. 
    /// Dimensions will be set to minimum 1 if a value < 1 is used.
    pub fn new_empty(dimensions: usize) -> Self {
        if dimensions < 1 {
            Self { len: 1, values: vec![0.0] }
        } else {
            Self { len: dimensions, values: vec![0.0;dimensions] }
        }
    }

    /// Scales VecD by scalar.
    pub fn scale(&mut self, n: f32) {
        for value in self.values.iter_mut() {
            *value *= n;
        }
    }

    /// Magnitude of VecD.
    pub fn magnitude(&self) -> f32 {
        let sum: f32 = self.values.iter().map(|x| x*x).sum();
        sum.sqrt()
    }

    /// Creates a new normalized vector.
    pub fn normalized(&self) -> Self {
        let m = self.magnitude();
        Self { 
            len: self.len, 
            values: self.values.iter().map(|x| x/m).collect()
        }
    }

    /// Dot product with another VecD
    pub fn dot(&self, rhs: &Self) -> f32 {
        if self.len != rhs.len {
            panic!("Error: Tried to compute dot product of VecD with another VecD of different len");
        }

        let dot: f32 = self.values.iter().zip(rhs.values.iter()).map(|x| x.0*x.1).sum();

        dot
    }

    /// Prints vector to stdout, useful for debugging
    pub fn print(&self,letter: char) {
        print!("{letter}\u{20D7} = (");
        for i in 0..self.len {
            print!("{}",self[i]);
            if i != self.len - 1 {
                print!(",");
            }
        }
        print!(")");
    }
} 

impl Add for VecD {
    type Output = VecD;

    fn add(self, rhs: Self) -> Self::Output {
        if self.len != rhs.len {
            panic!("Error: Tried to compute Add for VecD with another VecD of different len");
        }

        Self {
            len: self.len,
            values: self.values.iter().zip(rhs.values).map(|x| x.0 + x.1).collect()
        }
    }
}

impl AddAssign for VecD {
    fn add_assign(&mut self, rhs: Self) {
        if self.len != rhs.len {
            panic!("Error: Tried to compute AddAssign for VecD with another VecD of different len");
        }

        for i in 0..self.len {
            self.values[i] += rhs.values[i];
        }
    }
}

impl Sub for VecD {
    type Output = VecD;

    fn sub(self, rhs: Self) -> Self::Output {
        if self.len != rhs.len {
            panic!("Error: Tried to compute Sub for VecD with another VecD of different len");
        }

        Self {
            len: self.len,
            values: self.values.iter().zip(rhs.values).map(|x| x.0 - x.1).collect()
        }
    }
}

impl SubAssign for VecD {
    fn sub_assign(&mut self, rhs: Self) {
        if self.len != rhs.len {
            panic!("Error: Tried to compute SubAssign of VecD with another VecD of different len");
        }

        for i in 0..self.len {
            self.values[i] -= rhs.values[i];
        }
    }
}

impl Index<usize> for VecD {
    type Output = f32;

    fn index(&self, index: usize) -> &Self::Output {
        &self.values[index]
    }
}

impl IndexMut<usize> for VecD {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.values[index]
    }
}

impl From<&[f32]> for VecD {
    fn from(value: &[f32]) -> Self {
        let len = value.len();
        let values: Vec<f32> = Vec::from(value);

        Self { len, values }
    }
}
