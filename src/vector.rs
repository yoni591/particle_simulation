use std::ops::{Add, AddAssign, Neg, Sub, SubAssign, Mul, MulAssign, Div, DivAssign};

use rand::{Rng, prelude::Distribution, distributions::Standard};

#[derive(Debug, Clone, Copy, Default)]
pub struct Vector {
    pub x: f64,
    pub y: f64
}

impl Vector {
    pub fn new(x: f64, y: f64) -> Self {
        Vector { x, y }
    }

    pub fn magnitude(&self) -> f64 {
        (self.x*self.x + self.y*self.y).powf(0.5)
    }

    pub fn distance(&self, other: &Vector) -> f64 {
        (self.clone()-other.clone()).magnitude()
    }

    pub fn normalized(&self) -> Self {
        self.clone() / self.magnitude()
    }
}

impl Distribution<Vector> for Standard {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Vector {
        Vector { x: rng.gen(), y: rng.gen() }
    }
}

impl PartialEq for Vector {
    fn eq(&self, other: &Self) -> bool {
        self.x.eq(&other.x) && self.y.eq(&other.y)
    }
}
impl Eq for Vector {}

impl From<[f64; 2]> for Vector {
    fn from(value: [f64; 2]) -> Self {
        Vector::new(value[0], value[1])
    }
}

impl Add for Vector {
    type Output = Vector;

    fn add(self, rhs: Self) -> Self::Output {
        Vector::new(self.x+rhs.x, self.y+rhs.y)
    }
}
impl AddAssign for Vector {
    fn add_assign(&mut self, rhs: Self) {
        *self = self.clone() + rhs
    }
}

macro_rules! impl_scalar_mul {
    ($($scalar:ty),*) => {
        $(
            impl Mul<$scalar> for Vector {
                type Output = Vector;

                fn mul(self, rhs: $scalar) -> Self::Output {
                    Vector::new(self.x * rhs as f64, self.y * rhs as f64)
                }
            }

            impl Mul<Vector> for $scalar {
                type Output = Vector;

                fn mul(self, rhs: Vector) -> Self::Output {
                    rhs * self
                }
            }


            impl MulAssign<$scalar> for Vector {
                fn mul_assign(&mut self, rhs: $scalar) {
                    *self = *self * rhs
                }
            }
        )*
    };
}
impl_scalar_mul!(u8, u16, u32, u64, u128, i8, i16, i32, i64, i128, f32, f64);

macro_rules! impl_scalar_div {
    ($($scalar:ty),*) => {
        $(
            impl Div<$scalar> for Vector {
                type Output = Vector;

                fn div(self, rhs: $scalar) -> Self::Output {
                    Vector::new(self.x / rhs as f64, self.y / rhs as f64)
                }
            }

            impl DivAssign<$scalar> for Vector {
                fn div_assign(&mut self, rhs: $scalar) {
                    *self = *self / rhs
                }
            }
        )*
    };
}
impl_scalar_div!(u8, u16, u32, u64, u128, i8, i16, i32, i64, i128, f32, f64);


impl Neg for Vector {
    type Output = Vector;
    
    fn neg(self) -> Self::Output {
        -1*self
    }
}

impl Sub for Vector {
    type Output = Vector;

    fn sub(self, rhs: Self) -> Self::Output {
        self + (-rhs)
    }
}
impl SubAssign for Vector {
    fn sub_assign(&mut self, rhs: Self) {
        *self = self.to_owned() - rhs
    }
}
