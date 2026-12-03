use std::ops::{Neg, Add, Sub, Mul, Div, Rem, AddAssign};

use super::tokenizer::{Token, Sign};

#[derive(PartialEq, Debug)]
pub enum Expression {
	Number(Number),
	Function { name: String, args: Vec<Expression> }
}

impl<T: Into<Number>> From<T> for Expression {
	fn from(val: T) -> Self {
		Self::Number(val.into())
	}
}


#[derive(PartialEq, Debug, Copy, Clone)]
pub enum Number {
	Int(i64),
	Float(f32),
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

impl From<i64> for Number {
	fn from(number: i64) -> Self {
		Self::Int(number)
	}
}

impl From<f32> for Number {
	fn from(number: f32) -> Self {
		Self::Float(number)
	}
}

#[derive(PartialEq, Debug)]
pub enum ParseError {
	Incomplete,
	Invalid,
	Empty,
}

pub type ParseResult = Result<Expression, ParseError>;

struct Parser {
	tokens: Vec<Token>,
	index: usize,
}

impl Parser {
	fn get_token(&mut self) -> Option<&Token> {
		if self.index >= self.tokens.len() {
			return None;
		}
		let res = Some(&self.tokens[self.index]);
		self.index += 1;
		res
	}

	fn unget_token(&mut self) {
		if self.index > 0 {
			self.index -= 1;
		}
	}

	fn parse_expression(&mut self) -> ParseResult {
		match self.get_token() {
			Some(Token::LParen) => self.parse_function(),
			Some(Token::Sign(_)) |
			Some(Token::Int(_)) |
			Some(Token::Float(_)) => {
				self.unget_token();
				self.parse_number()
			},
			Some(Token::Ident(_)) |
			Some(Token::RParen) => Err(ParseError::Invalid),
			None => Err(ParseError::Empty),
		}
	}

	fn parse_function(&mut self) -> ParseResult {
		let Some(Token::Ident(name)) = self.get_token() else {
			return Err(ParseError::Invalid);
		};
		let name = name.clone();
		let mut args = vec![];
		loop {
			match self.get_token() {
				Some(Token::RParen) => break Ok(Expression::Function { name, args }),
				Some(_) => {
					self.unget_token();
					args.push(self.parse_expression()?);
				},
				None => return Err(ParseError::Incomplete),
			};
		}
	}

	fn parse_number(&mut self) -> ParseResult {
		let mut negative = false;
		let mut token = self.get_token();
		if let Some(Token::Sign(sign)) = token {
			negative = *sign == Sign::Minus;
			token = self.get_token();
		};
		match token {
			Some(Token::Int(int)) => Ok(Expression::from(i64::from(*int) * if negative { -1 } else { 1 })),
			Some(Token::Float(float)) => Ok(Expression::from(float * if negative { -1.0 } else { 1.0 })),
			_ => Err(ParseError::Invalid)
		}
	}
}

impl From<Vec<Token>> for Parser {
	fn from(tokens: Vec<Token>) -> Self {
		Self {
			tokens,
			index: 0,
		}
	}
}


pub fn parse_tokens(tokens: Vec<Token>) -> ParseResult {
	let mut parser = Parser::from(tokens);
	parser.parse_expression()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn parsing_ints() {
		assert_eq!(
			parse_tokens(vec![
				Token::Int(10),
			]),
			Ok(10.into())
		);
		assert_eq!(
			parse_tokens(vec![
				Token::Int(2),
			]),
			Ok(2.into())
		);
		assert_eq!(
			parse_tokens(vec![
				Token::Sign(Sign::Plus),
				Token::Int(1),
			]),
			Ok(1.into())
		);
		assert_eq!(
			parse_tokens(vec![
				Token::Sign(Sign::Minus),
				Token::Int(4),
			]),
			Ok((-4).into())
		);
	}

	#[test]
	fn parsing_floats() {
		assert_eq!(
			parse_tokens(vec![
				Token::Float(10.5),
			]),
			Ok(10.5.into())
		);
		assert_eq!(
			parse_tokens(vec![
				Token::Float(2.1),
			]),
			Ok(2.1.into())
		);
		assert_eq!(
			parse_tokens(vec![
				Token::Sign(Sign::Plus),
				Token::Float(1.0),
			]),
			Ok(1.0.into())
		);
		assert_eq!(
			parse_tokens(vec![
				Token::Sign(Sign::Minus),
				Token::Float(4.03),
			]),
			Ok((-4.03).into())
		);
	}

	#[test]
	fn parsing_functions() {
		assert_eq!(
			parse_tokens(vec![
				Token::LParen,
				Token::Ident("add".into()),
				Token::Int(1),
				Token::Float(2.5),
				Token::Int(5),
				Token::RParen,
			]),
			Ok(Expression::Function {
				name: "add".into(),
				args: vec![
					1.into(),
					2.5.into(),
					5.into(),
				],
			})
		);
		assert_eq!(
			parse_tokens(vec![
				Token::LParen,
				Token::Ident("mult".into()),
				Token::Int(2),
				Token::Sign(Sign::Minus),
				Token::Int(1),
				Token::RParen,
			]),
			Ok(Expression::Function {
				name: "mult".into(),
				args: vec![
					2.into(),
					(-1).into(),
				],
			})
		);
		assert_eq!(
			parse_tokens(vec![
				Token::LParen,
				Token::Ident("sub".into()),
				Token::Int(50),
				Token::LParen,
				Token::Ident("div".into()),
				Token::Int(50),
				Token::Int(2),
				Token::RParen,
				Token::RParen,
			]),
			Ok(Expression::Function {
				name: "sub".into(),
				args: vec![
					50.into(),
					Expression::Function {
						name: "div".into(),
						args: vec![
							50.into(),
							2.into(),
						],
					}
				],
			})
		);
	}

	#[test]
	fn invalid_functions() {
		assert_eq!(
			parse_tokens(vec![
				Token::Sign(Sign::Plus),
				Token::Sign(Sign::Plus),
				Token::Int(5),
			]),
			Err(ParseError::Invalid)
		);
		assert_eq!(
			parse_tokens(vec![
				Token::Sign(Sign::Minus),
				Token::Sign(Sign::Minus),
				Token::Float(4.03),
			]),
			Err(ParseError::Invalid)
		);
		assert_eq!(
			parse_tokens(vec![
				Token::Ident("add".into()),
			]),
			Err(ParseError::Invalid)
		);
		assert_eq!(
			parse_tokens(vec![
				Token::RParen,
			]),
			Err(ParseError::Invalid)
		);
		assert_eq!(
			parse_tokens(vec![
				Token::LParen,
				Token::RParen,
			]),
			Err(ParseError::Invalid)
		);
	}

	#[test]
	fn incomplete_functions() {
		assert_eq!(
			parse_tokens(vec![
				Token::LParen,
				Token::Ident("sub".into()),
				Token::Int(50),
				Token::LParen,
				Token::Ident("div".into()),
				Token::Int(50),
				Token::Int(2),
				Token::RParen,
			]),
			Err(ParseError::Incomplete)
		);
		assert_eq!(
			parse_tokens(vec![
				Token::LParen,
				Token::Ident("add".into()),
				Token::Int(0),
				Token::Int(1),
				Token::Int(2),
				Token::Int(3),
				Token::Int(4),
				Token::Int(5),
				Token::Int(6),
				Token::Int(7),
				Token::Int(8),
				Token::Int(9),
				Token::Int(10),
				Token::Int(11),
				Token::Int(12),
				Token::Int(13),
				Token::Int(14),
				Token::Int(15),
				Token::Int(16),
				Token::Int(17),
				Token::Int(18),
				Token::Int(19),
				Token::Int(20),
				Token::Int(21),
				Token::Int(22),
				Token::Int(23),
				Token::Int(24),
				Token::Int(25),
				Token::Int(26),
				Token::Int(27),
				Token::Int(28),
				Token::Int(29),
				Token::Int(30),
				Token::Int(31),
				Token::Int(32),
				Token::Int(33),
				Token::Int(34),
				Token::Int(35),
				Token::Int(36),
				Token::Int(37),
				Token::Int(38),
				Token::Int(39),
				Token::Int(40),
				Token::Int(41),
				Token::Int(42),
				Token::Int(43),
				Token::Int(44),
				Token::Int(45),
				Token::Int(46),
				Token::Int(47),
				Token::Int(48),
				Token::Int(49),
				Token::Int(50),
			]),
			Err(ParseError::Incomplete)
		);
	}

	#[test]
	fn empty() {
		assert_eq!(
			parse_tokens(vec![]),
			Err(ParseError::Empty)
		);
	}

	#[test]
	fn number_from() {
		assert_eq!(Number::Int(10), Number::from(10));
		assert_eq!(Number::Float(10.0), Number::from(10.0));
		assert_eq!(Number::Int(10), 10i64.into());
		assert_eq!(Number::Float(10.0), 10.0.into());
	}

	#[test]
	fn expression_from() {
		assert_eq!(Expression::from(10), Expression::from(10));
		assert_eq!(Expression::from(10.0), Expression::from(10.0));
		assert_eq!(Expression::from(10), 10i64.into());
		assert_eq!(Expression::from(10.0), 10.0.into());
	}
}
