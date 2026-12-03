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

impl Number {
	fn to_float(&self) -> Self {
		match self {
			Self::Int(i) => Self::Float(*i as f32),
			Self::Float(_) => *self,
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
			Some(Token::Int(int)) => Ok(Expression::Number(Number::from(i64::from(*int) * if negative { -1 } else { 1 }))),
			Some(Token::Float(float)) => Ok(Expression::Number(Number::from(float * if negative { -1.0 } else { 1.0 }))),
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
			Ok(Expression::Number(Number::from(10)))
		);
		assert_eq!(
			parse_tokens(vec![
				Token::Int(2),
			]),
			Ok(Expression::Number(Number::from(2)))
		);
		assert_eq!(
			parse_tokens(vec![
				Token::Sign(Sign::Plus),
				Token::Int(1),
			]),
			Ok(Expression::Number(Number::from(1)))
		);
		assert_eq!(
			parse_tokens(vec![
				Token::Sign(Sign::Minus),
				Token::Int(4),
			]),
			Ok(Expression::Number(Number::from(-4)))
		);
	}

	#[test]
	fn parsing_floats() {
		assert_eq!(
			parse_tokens(vec![
				Token::Float(10.5),
			]),
			Ok(Expression::Number(Number::from(10.5)))
		);
		assert_eq!(
			parse_tokens(vec![
				Token::Float(2.1),
			]),
			Ok(Expression::Number(Number::from(2.1)))
		);
		assert_eq!(
			parse_tokens(vec![
				Token::Sign(Sign::Plus),
				Token::Float(1.0),
			]),
			Ok(Expression::Number(Number::from(1.0)))
		);
		assert_eq!(
			parse_tokens(vec![
				Token::Sign(Sign::Minus),
				Token::Float(4.03),
			]),
			Ok(Expression::Number(Number::from(-4.03)))
		);
	}

	#[test]
	fn parsing_functions() {
		assert_eq!(
			parse_tokens(vec![
				Token::LParen,
				Token::Ident(String::from("add")),
				Token::Int(1),
				Token::Float(2.5),
				Token::Int(5),
				Token::RParen,
			]),
			Ok(Expression::Function {
				name: String::from("add"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2.5)),
					Expression::Number(Number::from(5)),
				],
			})
		);
		assert_eq!(
			parse_tokens(vec![
				Token::LParen,
				Token::Ident(String::from("mult")),
				Token::Int(2),
				Token::Sign(Sign::Minus),
				Token::Int(1),
				Token::RParen,
			]),
			Ok(Expression::Function {
				name: String::from("mult"),
				args: vec![
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(-1)),
				],
			})
		);
		assert_eq!(
			parse_tokens(vec![
				Token::LParen,
				Token::Ident(String::from("sub")),
				Token::Int(50),
				Token::LParen,
				Token::Ident(String::from("div")),
				Token::Int(50),
				Token::Int(2),
				Token::RParen,
				Token::RParen,
			]),
			Ok(Expression::Function {
				name: String::from("sub"),
				args: vec![
					Expression::Number(Number::from(50)),
					Expression::Function {
						name: String::from("div"),
						args: vec![
							Expression::Number(Number::from(50)),
							Expression::Number(Number::from(2)),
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
				Token::Ident(String::from("add")),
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
				Token::Ident(String::from("sub")),
				Token::Int(50),
				Token::LParen,
				Token::Ident(String::from("div")),
				Token::Int(50),
				Token::Int(2),
				Token::RParen,
			]),
			Err(ParseError::Incomplete)
		);
		assert_eq!(
			parse_tokens(vec![
				Token::LParen,
				Token::Ident(String::from("add")),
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
		assert_eq!(Expression::Number(Number::from(10)), Expression::from(10));
		assert_eq!(Expression::Number(Number::from(10.0)), Expression::from(10.0));
		assert_eq!(Expression::Number(Number::from(10)), 10i64.into());
		assert_eq!(Expression::Number(Number::from(10.0)), 10.0.into());

	}
}
