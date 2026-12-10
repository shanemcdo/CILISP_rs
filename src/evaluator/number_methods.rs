use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Rem, Sub};
use super::*;

impl PartialEq for Number {
	fn eq(&self, other: &Self) -> bool {
		let precision = 1e-5;
		match (*self, *other) {
			(Self::Int(self_inner), Self::Int(self_other)) => self_inner == self_other,
			// TODO: decide whether putting almost equal within the eq function is okay.
			(Self::Float(self_inner), Self::Float(self_other)) => (self_inner.is_infinite() && self_other.is_infinite())
				|| (self_inner - self_other).abs() < precision,
			_ => false,
		}
	}
}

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

impl MulAssign for Number {
	fn mul_assign(&mut self, other: Self) {
		*self = *self * other;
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
	pub fn cast(self, typ: Type) -> Self {
		match typ {
			Type::Int => self.to_int(),
			Type::Float => self.to_float().into(),
		}
	}

	pub fn to_int(self) -> Self {
		match self {
			Self::Int(_) => self,
			Self::Float(f) => (f as i64).into(),
		}
	}

	pub fn to_float(self) -> f32 {
		match self {
			Self::Int(i) => i as f32,
			Self::Float(f) => f,
		}
	}

	pub fn abs(self) -> Self {
		match self {
			Self::Int(i)   => i.abs().into(),
			Self::Float(f) => f.abs().into(),
		}
	}

	pub fn exp(self) -> Self {
		self.to_float().exp().into()
	}

	pub fn exp2(self) -> Self {
		self.to_float().exp2().into()
	}

	pub fn log(self) -> Self {
		self.to_float().ln().into()
	}

	pub fn sqrt(self) -> Self {
		self.to_float().sqrt().into()
	}

	pub fn cbrt(self) -> Self {
		self.to_float().cbrt().into()
	}

	pub fn hypot(self, other: Self) -> Self {
		self.to_float().hypot(other.to_float()).into()
	}
}
