use std::ops::{Add, Div, Mul};

/// length in meter
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
struct length (f64);
/// area in m^2
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
struct area (f64);
/// volume in m^3
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
struct volume (f64);

impl Add for length{
    type Output = length;

    fn add(self, rhs: Self) -> Self::Output {
        return Self::Output{0:self.0+rhs.0};
    }
}

impl Add for area{
    type Output = area;

    fn add(self, rhs: Self) -> Self::Output {
        return Self::Output{0:self.0+rhs.0};
    }
}

impl Add for volume{
    type Output = volume;

    fn add(self, rhs: Self) -> Self::Output {
        return Self::Output{0:self.0+rhs.0};
    }
}

impl Mul for length {
    type Output = area;

    fn mul(self, rhs: Self) -> Self::Output {
        return Self::Output{0:self.0*rhs.0};
    }
}

impl Mul<length> for area {
    type Output = volume;

    fn mul(self, rhs: length) -> Self::Output {
        return Self::Output{0:self.0*rhs.0};
    }
}

impl Div for length{
    type Output = f64;
    fn div(self, rhs: Self) -> Self::Output {
        return (self.0/rhs.0) as f64;
    }
}

impl Div for area{
    type Output = f64;
    fn div(self, rhs: Self) -> Self::Output {
        return (self.0/rhs.0) as f64;
    }
}

impl Div for volume{
    type Output = f64;
    fn div(self, rhs: Self) -> Self::Output {
        return (self.0/rhs.0) as f64;
    }
}

impl Mul<f64> for length{
    type Output = length;
    fn mul(self, rhs: f64) -> Self::Output {
        return Self::Output{0:self.0*rhs};
    }
}

pub(crate) fn task1main(){
    let l1 = length(1.0);
    let l2 = length(2.0);
    let a1 = area(10.0);
    println!{"Length: {:?}",l1+l2}
}