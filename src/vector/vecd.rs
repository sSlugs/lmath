use super::VecD;
use std::ops::{Index, IndexMut};

impl From<&[f32]> for VecD {
    fn from(value: &[f32]) -> Self {
        let len = value.len();
        let values: Vec<f32> = Vec::from(value);

        Self { len, values }
    }
}

// macro so u can easily create new dynamic vector
#[macro_export]
macro_rules! vecd {
    ($($x:expr),* $(,)?) => {
        vector::VecD::from(&[$($x as f32),*][..])
    };
}

// indexing via []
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
