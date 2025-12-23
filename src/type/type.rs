use anyhow::Result;

pub enum CmpBool {
    False,
    True,
    Null,
}

pub trait Cmp {
    fn eq(&self, rhs: &Self) -> CmpBool;
    fn ne(&self, rhs: &Self) -> CmpBool;
    fn lt(&self, rhs: &Self) -> CmpBool;
    fn le(&self, rhs: &Self) -> CmpBool;
    fn gt(&self, rhs: &Self) -> CmpBool;
    fn ge(&self, rhs: &Self) -> CmpBool;
}

pub trait MathOps {
    fn add(&self, rhs: &Self) -> Self;
    fn sub(&self, rhs: &Self) -> Self;
    fn mul(&self, rhs: &Self) -> Self;
    fn div(&self, rhs: &Self) -> Self;
    fn rem(&self, rhs: &Self) -> Self;
    fn min(&self, rhs: &Self) -> Self;
    fn max(&self, rhs: &Self) -> Self;
    fn sqrt(&self) -> Self;
    fn op_null(&self, rhs: &Self) -> Self;
    fn is_zero(&self) -> bool;
}

pub trait IsInlined {}

pub trait Serialization {
    fn serialize(&self, bytes: &mut [u8]) -> Result<()>;
    fn deserialize(bytes: &[u8]) -> Self;
}
