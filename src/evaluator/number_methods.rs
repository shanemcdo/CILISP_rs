use std::ops::{Neg, Add, Sub, Mul, Div, Rem, AddAssign};
use super::Number;

impl Neg for Number{
	type Output = Self;

	fn neg(self) -> Self {
		match self {
			Self::Int(inner)   => (-inner).into(),
			Self::Float(inner) => (-inner).into(),
		}
	}
}

impl Add for Number {
	type Output = Self;

	fn add(self, other: Self) -> Self {
		match (self, other) {
			(Self::Int(self_inner)   , Self::Int(other_inner))   => (self_inner        + other_inner       ).into(),
			(Self::Int(self_inner)   , Self::Float(other_inner)) => (self_inner as f32 + other_inner       ).into(),
			(Self::Float(self_inner) , Self::Int(other_inner))   => (self_inner        + other_inner as f32).into(),
			(Self::Float(self_inner) , Self::Float(other_inner)) => (self_inner        + other_inner       ).into(),
		}
	}
}

impl AddAssign for Number {
	fn add_assign(&mut self, other: Self) { 
		*self = *self + other;
	}
}

impl Sub for Number {
	type Output = Self;

	fn sub(self, other: Self) -> Self {
		match (self, other) {
			(Self::Int(self_inner)   , Self::Int(other_inner))   => (self_inner        - other_inner       ).into(),
			(Self::Int(self_inner)   , Self::Float(other_inner)) => (self_inner as f32 - other_inner       ).into(),
			(Self::Float(self_inner) , Self::Int(other_inner))   => (self_inner        - other_inner as f32).into(),
			(Self::Float(self_inner) , Self::Float(other_inner)) => (self_inner        - other_inner       ).into(),
		}
	}
}

impl Mul for Number {
	type Output = Self;

	fn mul(self, other: Self) -> Self {
		match (self, other) {
			(Self::Int(self_inner)   , Self::Int(other_inner))   => (self_inner        * other_inner       ).into(),
			(Self::Int(self_inner)   , Self::Float(other_inner)) => (self_inner as f32 * other_inner       ).into(),
			(Self::Float(self_inner) , Self::Int(other_inner))   => (self_inner        * other_inner as f32).into(),
			(Self::Float(self_inner) , Self::Float(other_inner)) => (self_inner        * other_inner       ).into(),
		}
	}
}

impl Div for Number {
	type Output = Self;

	fn div(self, other: Self) -> Self {
		match (self, other) {
			(Self::Int(self_inner)   , Self::Int(other_inner))   => (self_inner        / other_inner       ).into(),
			(Self::Int(self_inner)   , Self::Float(other_inner)) => (self_inner as f32 / other_inner       ).into(),
			(Self::Float(self_inner) , Self::Int(other_inner))   => (self_inner        / other_inner as f32).into(),
			(Self::Float(self_inner) , Self::Float(other_inner)) => (self_inner        / other_inner       ).into(),
		}
	}
}


impl Rem for Number {
	type Output = Self;

	fn rem(self, other: Self) -> Self {
		match (self, other) {
			(Self::Int(self_inner)   , Self::Int(other_inner))   => (self_inner        % other_inner       ).into(),
			(Self::Int(self_inner)   , Self::Float(other_inner)) => (self_inner as f32 % other_inner       ).into(),
			(Self::Float(self_inner) , Self::Int(other_inner))   => (self_inner        % other_inner as f32).into(),
			(Self::Float(self_inner) , Self::Float(other_inner)) => (self_inner        % other_inner       ).into(),
		}
	}
}

impl Number {
	pub fn to_float(self) -> Self {
		match self {
			Self::Int(i) => (i as f32).into(),
			Self::Float(_)    => self,
		}
	}

	pub fn abs(self) -> Self {
		match self {
			Self::Int(i)   => i.abs().into(),
			Self::Float(f) => f.abs().into(),
		}
	}
}
