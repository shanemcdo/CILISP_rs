use super::tokenizer::{Token, Sign, Keyword, Type, TokenizerError, tokenize_string};

#[derive(PartialEq, Debug, Clone)]
pub enum Expression {
	Number(Number),
	Symbol(String),
	Let {
		symbols: Vec<(Option<Type>, String, Definition)>,
		expr: Box<Expression>
	},
	Cond {
		condition: Box<Expression>,
		true_expr: Box<Expression>,
		false_expr: Box<Expression>,
	},
	Function { name: String, args: Vec<Expression> },
	Quit,
}

impl<T: Into<Number>> From<T> for Expression {
	fn from(val: T) -> Self {
		Self::Number(val.into())
	}
}

#[derive(PartialEq, Debug, Clone)]
pub enum Definition {
	Expression(Expression),
	Lambda {
		args: Vec<String>,
		expr: Expression,
	}
}

#[derive(Debug, Copy, Clone)]
pub enum Number {
	Int(i64),
	Float(f32),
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
	TokenizerError(TokenizerError),
}

impl ParseError {
	pub fn empty_incomplete(self) -> Self {
		match self {
			ParseError::Empty => ParseError::Incomplete,
			err => err,
		}
	}
}

pub type ParseResult = Result<Expression, ParseError>;

struct Parser<'a> {
	tokens: &'a[Token],
	index: usize,
}

impl Parser<'_> {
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

	fn expect_token(&mut self, token: Token) -> Result<(), ParseError> {
		match self.get_token() {
			Some(other) if *other == token => Ok(()),
			Some(_) => Err(ParseError::Invalid),
			None => Err(ParseError::Incomplete),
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
			Some(Token::Ident(name)) => Ok(Expression::Symbol(name.clone())),
			Some(Token::Type(_)) |
			Some(Token::Keyword(Keyword::Cond)) |
			Some(Token::Keyword(Keyword::Let)) |
			Some(Token::Keyword(Keyword::Lambda)) |
			Some(Token::RParen) => Err(ParseError::Invalid),
			Some(Token::Keyword(Keyword::Quit)) => Ok(Expression::Quit),
			None => Err(ParseError::Empty),
		}
	}

	fn parse_let_expression(&mut self) -> ParseResult {
		// note: first two parens of let expression already read in and confirmed
		// v v
		// ( ( let ( x 0 ) ) x )
		self.expect_token(Token::Keyword(Keyword::Let))?;
		let mut symbols = vec![];
		loop {
			match self.get_token() {
				Some(Token::RParen) => break,
				Some(Token::LParen) => (),
				Some(_) => return Err(ParseError::Invalid),
				None => return Err(ParseError::Incomplete),
			}
			let typ = match self.get_token() {
				Some(Token::Type(t)) => Some(*t),
				_ => {
					self.unget_token();
					None
				},
			};
			let symbol = match self.get_token() {
				Some(Token::Ident(name)) => name.clone(),
				Some(_) => return Err(ParseError::Invalid),
				None => return Err(ParseError::Incomplete),
			};
			let args = match self.get_token() {
				Some(Token::Keyword(Keyword::Lambda)) => Some(self.parse_args()?),
				_ => {
					self.unget_token();
					None
				}
			};
			let expr = self.parse_expression().map_err(ParseError::empty_incomplete)?;
			let def = if let Some(args) = args {
				Definition::Lambda { args, expr }
			} else {
				Definition::Expression(expr)
			};
			symbols.push((typ, symbol, def));
			self.expect_token(Token::RParen)?;
		};
		if symbols.is_empty() {
			return Err(ParseError::Invalid);
		}
		let expr = Box::new(self.parse_expression().map_err(ParseError::empty_incomplete)?);
		self.expect_token(Token::RParen)?;
		Ok(Expression::Let { symbols, expr })
	}

	fn parse_args(&mut self) -> Result<Vec<String>, ParseError> {
		// note: first paren, name, and Lambda have allready been read in and confirmed
		// only call from within parse_let_expression. Do not parse anything after arg
		// list. that will be handled when returning to parse_let_expression
		// v   v      v           x  x  x x x x
		// ( myadd lambda ( x y ) ( add x y ) )
		self.expect_token(Token::LParen)?;
		let mut args = vec![];
		loop {
			match self.get_token() {
				Some(Token::Ident(name)) => args.push(name.clone()),
				Some(Token::RParen) => break Ok(args),
				Some(_) => break Err(ParseError::Invalid),
				None => break Err(ParseError::Incomplete),
			}
		}
	}

	fn parse_cond(&mut self) -> ParseResult {
		// note: first paren, and keyword of cond expression already read in and confirmed
		// v vvvv
		// ( cond 1 2 3 )
		//
		let condition = Box::new(self.parse_expression().map_err(ParseError::empty_incomplete)?);
		let true_expr = Box::new(self.parse_expression().map_err(ParseError::empty_incomplete)?);
		let false_expr = Box::new(self.parse_expression().map_err(ParseError::empty_incomplete)?);
		self.expect_token(Token::RParen)?;
		Ok(Expression::Cond {
			condition,
			true_expr,
			false_expr,
		})
	}

	fn parse_function(&mut self) -> ParseResult {
		// note: first parens of function expression already read in and confirmed
		// v
		// ( add 1 2 )
		let name = match self.get_token() {
			Some(Token::Ident(name)) => Ok(name),
			Some(Token::LParen) => return self.parse_let_expression(),
			Some(Token::Keyword(Keyword::Cond)) => return self.parse_cond(),
			Some(_) => Err(ParseError::Invalid),
			None => Err(ParseError::Incomplete)
		}?.clone();
		let mut args = vec![];
		loop {
			match self.get_token() {
				Some(Token::RParen) => break Ok(Expression::Function { name, args }),
				Some(_) => {
					self.unget_token();
					args.push(self.parse_expression().map_err(ParseError::empty_incomplete)?);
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

impl<'a> From<&'a[Token]> for Parser<'a> {
	fn from(tokens: &'a[Token]) -> Self {
		Self {
			tokens,
			index: 0,
		}
	}
}


pub fn parse_tokens_index(tokens: &[Token], index: &mut usize) -> ParseResult {
	let mut parser = Parser::from(tokens);
	let res = parser.parse_expression();
	*index = parser.index;
	res
}

#[allow(dead_code)]
pub fn parse_tokens(tokens: &[Token]) -> ParseResult {
	let mut _i = 0usize;
	parse_tokens_index(tokens, &mut _i)
}

#[allow(dead_code)]
pub fn parse_string(string: &str) -> ParseResult {
	parse_tokens(&tokenize_string(string).map_err(ParseError::TokenizerError)?)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn parsing_ints() {
		assert_eq!(
			parse_tokens(&[
				Token::Int(10),
			]),
			Ok(10.into())
		);
		assert_eq!(
			parse_tokens(&[
				Token::Int(2),
			]),
			Ok(2.into())
		);
		assert_eq!(
			parse_tokens(&[
				Token::Sign(Sign::Plus),
				Token::Int(1),
			]),
			Ok(1.into())
		);
		assert_eq!(
			parse_tokens(&[
				Token::Sign(Sign::Minus),
				Token::Int(4),
			]),
			Ok((-4).into())
		);
	}

	#[test]
	fn parsing_floats() {
		assert_eq!(
			parse_tokens(&[
				Token::Float(10.5),
			]),
			Ok(10.5.into())
		);
		assert_eq!(
			parse_tokens(&[
				Token::Float(2.1),
			]),
			Ok(2.1.into())
		);
		assert_eq!(
			parse_tokens(&[
				Token::Sign(Sign::Plus),
				Token::Float(1.0),
			]),
			Ok(1.0.into())
		);
		assert_eq!(
			parse_tokens(&[
				Token::Sign(Sign::Minus),
				Token::Float(4.03),
			]),
			Ok((-4.03).into())
		);
	}

	#[test]
	fn parsing_functions() {
		assert_eq!(
			parse_tokens(&[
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
			parse_tokens(&[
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
			parse_tokens(&[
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
			parse_tokens(&[
				Token::Sign(Sign::Plus),
				Token::Sign(Sign::Plus),
				Token::Int(5),
			]),
			Err(ParseError::Invalid)
		);
		assert_eq!(
			parse_tokens(&[
				Token::Sign(Sign::Minus),
				Token::Sign(Sign::Minus),
				Token::Float(4.03),
			]),
			Err(ParseError::Invalid)
		);
		assert_eq!(
			parse_tokens(&[
				Token::Ident("add".into()),
			]),
			Ok(Expression::Symbol("add".into()))
		);
		assert_eq!(
			parse_tokens(&[
				Token::RParen,
			]),
			Err(ParseError::Invalid)
		);
		assert_eq!(
			parse_tokens(&[
				Token::LParen,
				Token::RParen,
			]),
			Err(ParseError::Invalid)
		);
		assert_eq!(
			parse_string("((let) x)"),
			Err(ParseError::Invalid)
		);
	}

	#[test]
	fn incomplete_functions() {
		assert_eq!(
			parse_tokens(&[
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
			parse_tokens(&[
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
	fn let_expression() {
		assert_eq!(
			parse_tokens(&[
				Token::LParen,
				Token::LParen,
				Token::Keyword(Keyword::Let),
				Token::LParen,
				Token::Ident("x".into()),
				Token::Int(0),
				Token::RParen,
				Token::RParen,
				Token::Ident("x".into()),
				Token::RParen,
			]),
			Ok(Expression::Let {
				symbols: vec![
					(None, "x".into(), Definition::Expression(0.into())),
				],
				expr: Box::new(Expression::Symbol("x".into())),
			})
		);
		assert_eq!(
			parse_string("((let (x 5) (y 10)) (add x y))"),
			Ok(Expression::Let {
				symbols: vec![
					(None, "x".into(), Definition::Expression(5.into())),
					(None, "y".into(), Definition::Expression(10.into())),
				],
				expr: Box::new(Expression::Function {
					name: "add".into(),
					args: vec![
						Expression::Symbol("x".into()),
						Expression::Symbol("y".into()),
					]
				})
			})
		);
	}

	#[test]
	fn empty() {
		assert_eq!(
			parse_tokens(&[]),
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

	#[test]
	fn test_parse_string() {
		assert_eq!(
			parse_string("(add 3 6 9.0)"),
			Ok(Expression::Function {
				name: "add".into(),
				args: vec![
					3.into(),
					6.into(),
					9.0.into(),
				],
			})
		);
		assert_eq!(
			parse_string("(mult 4 -9.0 -1)"),
			Ok(Expression::Function {
				name: "mult".into(),
				args: vec![
					4.into(),
					(-9.0).into(),
					(-1).into(),
				],
			})
		);
	}

	#[test]
	fn casting() {
		assert_eq!(
			parse_tokens(&[
				Token::LParen,
				Token::LParen,
				Token::Keyword(Keyword::Let),
				Token::LParen,
				Token::Type(Type::Int),
				Token::Ident("x".into()),
				Token::Int(0),
				Token::RParen,
				Token::RParen,
				Token::Ident("x".into()),
				Token::RParen,
			]),
			Ok(Expression::Let {
				symbols: vec![
					(Some(Type::Int), "x".into(), Definition::Expression(0.into())),
				],
				expr: Box::new(Expression::Symbol("x".into())),
			})
		);
	}

	#[test]
	fn cond() {
		assert_eq!(
			parse_tokens(&[
				Token::LParen,
				Token::Keyword(Keyword::Cond),
				Token::Int(1),
				Token::Int(2),
				Token::Int(3),
				Token::RParen,
			]),
			Ok(Expression::Cond {
				condition: Box::new(Expression::Number(Number::Int(1))),
				true_expr: Box::new(Expression::Number(Number::Int(2))),
				false_expr: Box::new(Expression::Number(Number::Int(3))),
			})
		);
	}

	#[test]
	fn lambda() {
		assert_eq!(
			// ((let (f lambda (x) 0)) (f 1))
			parse_tokens(&[
				Token::LParen,
				Token::LParen,
				Token::Keyword(Keyword::Let),
				Token::LParen,
				Token::Ident("f".into()),
				Token::Keyword(Keyword::Lambda),
				Token::LParen,
				Token::Ident("x".into()),
				Token::RParen,
				Token::Int(0),
				Token::RParen,
				Token::RParen,
				Token::LParen,
				Token::Ident("f".into()),
				Token::Int(1),
				Token::RParen,
				Token::RParen,
			]),
			Ok(Expression::Let {
				symbols: vec![
					(None, "f".into(), Definition::Lambda {
						args: vec![ "x".into() ],
						expr: 0.into(),
					}),
				],
				expr: Box::new(Expression::Function {
					name: "f".into(),
					args: vec! [ 1.into() ],
				})
			})
		);
	}
}
