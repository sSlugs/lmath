use std::ops::{Index, IndexMut};

pub mod arithmetic;
pub mod operations;

/// Matrix, The default dynamic matrix structure holds arbitrary number of rows and cols
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    values: Vec<f32>
}

// useful base methods for matrix
impl Matrix {
    /// Creates new matrix using a reference to a slice. Index 0 of the slice is mapped to (x:0, y:0) and the "cols"th element in the slice is mapped to (x:0, y:1).
    /// If slice is too small the rest of matrix will be filled with 0s. If slice is too big the
    /// matrix will ignore all extra values.
    pub fn new(rows: usize, cols: usize, slice: &[f32]) -> Self {
        let len = rows*cols;
        let mut values = Vec::from(slice);
        values.resize(len, 0.0);

        Self { 
            rows, 
            cols, 
            values,
        }
    }

    /// Creates new matrix filled with zeros.
    pub fn new_empty(rows: usize, cols: usize) -> Self {
        Self { 
            rows, 
            cols, 
            values: Vec::with_capacity(rows*cols)
        }
    }

    /// Safely get reference to value at x,y.
    pub fn get(&self, x: usize, y: usize) -> Option<&f32> {
        if x >= self.cols || y >= self.rows {
            None
        } else {
            Some(&self.values[x*self.rows + y])
        }
    }

    /// Safely get mutable reference to value at x,y
    pub fn get_mut(&mut self, x: usize, y: usize) -> Option<&mut f32> {
        if x >= self.cols || y >= self.rows {
            None
        } else {
            Some(&mut self.values[y*self.rows + x])
        }
    }
}

/// Allows direct immutable indexing via [] using a tuple, will panic if out of bounds
impl Index<(usize,usize)> for Matrix {
    type Output = f32;

    fn index(&self, index: (usize,usize)) -> &Self::Output {
        &self.values[index.1*self.rows + index.0]
    }
}

/// Allows direct mutable indexing via [] using a tuple, will panic if out of bounds
impl IndexMut<(usize,usize)> for Matrix {
    fn index_mut(&mut self, index: (usize,usize)) -> &mut Self::Output {
        &mut self.values[index.1*self.rows + index.0]
    }
}


