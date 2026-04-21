// TODO: implement the necessary traits to make the test compile and pass.

use std::ops::Add;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WrappingU32 {
    value: u32,
}

impl WrappingU32 {
    pub fn new(value: u32) -> Self {
        Self { value }
    }
}

impl Add for WrappingU32 {
    type Output = Self;

    fn add(self, other : WrappingU32) -> Self::Output {
        WrappingU32::new(self.value.wrapping_add(other.value))
    }

}