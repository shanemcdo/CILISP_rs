#[derive(PartialEq, Debug)]
pub enum Token {
	LParen,
	RParen,
	Ident(String),
	Sign(Sign),
	Int(u32),
	Float(f32),
	Type(Type),
	Keyword(Keyword),
}

#[derive(PartialEq, Debug)]
pub enum Keyword { Quit, Let, Cond, Lambda }

#[derive(PartialEq, Debug, Copy, Clone)]
pub enum Type { Int, Float }

#[derive(PartialEq, Debug)]
pub enum Sign { Plus, Minus }

#[derive(PartialEq, Debug)]
pub enum TokenizerError {
	UnexpectedChar(char),
	NumberParseError(String),
}

enum State {
	Start,
	Ident,
	Int,
	Float,
}

struct Tokenizer {
	characters: Vec<char>,
	index: usize,
}

impl Tokenizer {
	fn get_character(&mut self) -> Option<char> {
		if self.index >= self.characters.len() {
			return None;
		}
		let res =Some(self.characters[self.index]);
		self.index += 1;
		res
	}

	fn unget_character(&mut self) {
		if self.index > 0 {
			self.index -= 1;
		}
	}

	fn get_token(&mut self) -> Result<Option<Token>, TokenizerError> {
		let mut state = State::Start;
		let mut partial = vec![];
		loop {
			let ch = self.get_character();
			match state {
				State::Start => match ch {
					Some('(') => return Ok(Some(Token::LParen)),
					Some(')') => return Ok(Some(Token::RParen)),
					Some('-') => return Ok(Some(Token::Sign(Sign::Minus))),
					Some('+') => return Ok(Some(Token::Sign(Sign::Plus))),
					Some('a'..='z' | 'A'..='Z' | '_' | '$') => {
						state = State::Ident;
						partial.push(ch.unwrap());
					},
					Some('0'..='9') => {
						state = State::Int;
						partial.push(ch.unwrap());
					},
					Some(' '|'\t'|'\n') => {},
					Some(ch) => return Err(TokenizerError::UnexpectedChar(ch)),
					None => return Ok(None),
				}
				State::Ident => match ch {
					Some('a'..='z' | 'A'..='Z' | '_' | '$' | '0'..='9') => partial.push(ch.unwrap()),
					_ => {
						if ch.is_some() {
							self.unget_character();
						}
						let string: String = partial.iter().collect();
						return Ok(Some(match string.as_str() {
							"int" => Token::Type(Type::Int),
							"float" => Token::Type(Type::Float),
							"quit" => Token::Keyword(Keyword::Quit),
							"let" => Token::Keyword(Keyword::Let),
							"cond" => Token::Keyword(Keyword::Cond),
							"lambda" => Token::Keyword(Keyword::Lambda),
							_ => Token::Ident(string),
						}))
					}
				}
				State::Int => match ch {
					Some('0'..='9'|'.') => {
						let ch = ch.unwrap();
						if ch == '.' {
							state = State::Float;
						}
						partial.push(ch);
					},
					_ => {
						if ch.is_some() {
							self.unget_character();
						}
						let s = partial.iter().collect::<String>();
						return match s.parse::<u32>() {
							Ok(parsed) => Ok(Some(Token::Int(parsed))),
							Err(_) => Err(TokenizerError::NumberParseError(s)),
						}
					}
				},
				State::Float => match ch {
					Some('0'..='9') => partial.push(ch.unwrap()),
					_ => {
						if ch.is_some() {
							self.unget_character();
						}
						let s = partial.iter().collect::<String>();
						return match s.parse::<f32>() {
							Ok(parsed) => Ok(Some(Token::Float(parsed))),
							Err(_) => Err(TokenizerError::NumberParseError(s)),
						}
					}
				}
			}
		}
	}
}

impl From<String> for Tokenizer {
	fn from(s: String) -> Self {
		Self {
			characters: s.chars().collect(),
			index: 0,
		}
	}
}


// TODO: impl iter for Tokenizer

pub fn tokenize_string(s: String) -> Result<Vec<Token>, TokenizerError> {
	let mut tokenizer = Tokenizer::from(s);
	let mut res = vec![];
	while let Some(token) = tokenizer.get_token()? {
		res.push(token);
	}
	Ok(res)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn token_equality() {
		assert_eq!(Token::LParen, Token::LParen);
		assert_eq!(Token::RParen, Token::RParen);
		assert_ne!(Token::LParen, Token::RParen);
		assert_eq!(Token::Ident("add".into()), Token::Ident("add".into()));
		assert_ne!(Token::Ident("add".into()), Token::Ident("sub".into()));
		assert_eq!(Token::Sign(Sign::Plus), Token::Sign(Sign::Plus));
		assert_eq!(Token::Sign(Sign::Minus), Token::Sign(Sign::Minus));
		assert_ne!(Token::Sign(Sign::Plus), Token::Sign(Sign::Minus));
		assert_eq!(Token::Int(10), Token::Int(10));
		assert_ne!(Token::Int(10), Token::Int(20));
		assert_eq!(Token::Float(10.0), Token::Float(10.0));
		assert_ne!(Token::Float(10.0), Token::Float(10.11));
	}

	#[test]
	fn tokenizing_paren() {
		assert_eq!(
			tokenize_string("(".into()),
			Ok(vec![ Token::LParen ])
		);
		assert_eq!(
			tokenize_string(")".into()),
			Ok(vec![ Token::RParen ])
		);
		assert_eq!(
			tokenize_string("( )".into()),
			Ok(vec![ Token::LParen, Token::RParen ])
		);
	}

	#[test]
	fn tokenizing_sign() {
		assert_eq!(
			tokenize_string("-".into()),
			Ok(vec![ Token::Sign(Sign::Minus) ])
		);
		assert_eq!(
			tokenize_string("+".into()),
			Ok(vec![ Token::Sign(Sign::Plus) ])
		);
		assert_eq!(
			tokenize_string("+++".into()),
			Ok(vec![ Token::Sign(Sign::Plus), Token::Sign(Sign::Plus), Token::Sign(Sign::Plus) ])
		);
		assert_eq!(
			tokenize_string("---".into()),
			Ok(vec![ Token::Sign(Sign::Minus), Token::Sign(Sign::Minus), Token::Sign(Sign::Minus) ])
		);
		assert_eq!(
			tokenize_string("+-+-+-".into()),
			Ok(vec![ Token::Sign(Sign::Plus), Token::Sign(Sign::Minus), Token::Sign(Sign::Plus), Token::Sign(Sign::Minus), Token::Sign(Sign::Plus), Token::Sign(Sign::Minus) ])
		);
	}

	#[test]
	fn tokenizing_ident() {
		assert_eq!(
			tokenize_string("add".into()),
			Ok(vec![ Token::Ident("add".into()) ])
		);
		assert_eq!(
			tokenize_string("add sub div mult".into()),
			Ok(vec![
				Token::Ident("add".into()),
				Token::Ident("sub".into()),
				Token::Ident("div".into()),
				Token::Ident("mult".into()),
			])
		);
		assert_eq!(
			tokenize_string("abc def dsdlkasmldkamslkdml ghi".into()),
			Ok(vec![
				Token::Ident("abc".into()),
				Token::Ident("def".into()),
				Token::Ident("dsdlkasmldkamslkdml".into()),
				Token::Ident("ghi".into()),
			])
		);
		assert_eq!(
			tokenize_string("abc_123 abc_def exp2".into()),
			Ok(vec![
				Token::Ident("abc_123".into()),
				Token::Ident("abc_def".into()),
				Token::Ident("exp2".into()),
			])
		);
		assert_eq!(
			tokenize_string("$123 $$a abc".into()),
			Ok(vec![
				Token::Ident("$123".into()),
				Token::Ident("$$a".into()),
				Token::Ident("abc".into()),
			])
		);
	}

	#[test]
	fn tokenizing_int() {
		assert_eq!(
			tokenize_string("1".into()),
			Ok(vec![ Token::Int(1) ])
		);
		assert_eq!(
			tokenize_string("1000000".into()),
			Ok(vec![ Token::Int(1_000_000) ])
		);
		assert_eq!(
			tokenize_string("1 2 213123123 3".into()),
			Ok(vec![
				Token::Int(1),
				Token::Int(2),
				Token::Int(213123123),
				Token::Int(3),
			])
		);
		let max = u32::MAX;
		assert_eq!(
			tokenize_string(max.to_string()),
			Ok(vec![ Token::Int(max) ])
		);
	}

	#[test]
	fn tokenizing_float() {
		assert_eq!(
			tokenize_string("1.0".into()),
			Ok(vec![ Token::Float(1.0) ])
		);
		assert_eq!(
			tokenize_string("1.5".into()),
			Ok(vec![ Token::Float(1.5) ])
		);
		assert_eq!(
			tokenize_string("1000000.0".into()),
			Ok(vec![ Token::Float(1_000_000.0) ])
		);
		assert_eq!(
			tokenize_string("1.0 2.5 213123123.1 3.333".into()),
			Ok(vec![
				Token::Float(1.0),
				Token::Float(2.5),
				Token::Float(213123123.1),
				Token::Float(3.333),
			])
		);
	}

	#[test]
	fn tokenizing_expr() {
		assert_eq!(
			tokenize_string("(add 1 2 3)".into()),
			Ok(vec![
				Token::LParen,
				Token::Ident("add".into()),
				Token::Int(1),
				Token::Int(2),
				Token::Int(3),
				Token::RParen,
			])
		);
		assert_eq!(
			tokenize_string("(sub 3.5 2)".into()),
			Ok(vec![
				Token::LParen,
				Token::Ident("sub".into()),
				Token::Float(3.5),
				Token::Int(2),
				Token::RParen,
			])
		);
		assert_eq!(
			tokenize_string("(mult -2.5 3)".into()),
			Ok(vec![
				Token::LParen,
				Token::Ident("mult".into()),
				Token::Sign(Sign::Minus),
				Token::Float(2.5),
				Token::Int(3),
				Token::RParen,
			])
		);
	}

	#[test]
	fn tokenizing_quit() {
		assert_eq!(
			tokenize_string("quit".into()),
			Ok(vec![ Token::Keyword(Keyword::Quit) ]),
		);
	}

	#[test]
	fn tokenizing_let() {
		assert_eq!(
			tokenize_string("let".into()),
			Ok(vec![ Token::Keyword(Keyword::Let) ]),
		);
		assert_eq!(
			tokenize_string("( (let (x 0)) x )".into()),
			Ok(vec![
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
		);
		assert_eq!(
			tokenize_string("( (let (x 0) (y 1)) (add x y) )".into()),
			Ok(vec![
				Token::LParen,
				Token::LParen,
				Token::Keyword(Keyword::Let),
				Token::LParen,
				Token::Ident("x".into()),
				Token::Int(0),
				Token::RParen,
				Token::LParen,
				Token::Ident("y".into()),
				Token::Int(1),
				Token::RParen,
				Token::RParen,
				Token::LParen,
				Token::Ident("add".into()),
				Token::Ident("x".into()),
				Token::Ident("y".into()),
				Token::RParen,
				Token::RParen,
			]),
		);
	}

	#[test]
	fn tokenizing_cast() {
		assert_eq!(
			tokenize_string("int".into()),
			Ok(vec![ Token::Type(Type::Int) ]),
		);
		assert_eq!(
			tokenize_string("float".into()),
			Ok(vec![ Token::Type(Type::Float) ]),
		);
		assert_eq!(
			tokenize_string("( (let (int x 0)) x )".into()),
			Ok(vec![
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
		);
		assert_eq!(
			tokenize_string("( (let (int x 0) (float y 1)) (add x y) )".into()),
			Ok(vec![
				Token::LParen,
				Token::LParen,
				Token::Keyword(Keyword::Let),
				Token::LParen,
				Token::Type(Type::Int),
				Token::Ident("x".into()),
				Token::Int(0),
				Token::RParen,
				Token::LParen,
				Token::Type(Type::Float),
				Token::Ident("y".into()),
				Token::Int(1),
				Token::RParen,
				Token::RParen,
				Token::LParen,
				Token::Ident("add".into()),
				Token::Ident("x".into()),
				Token::Ident("y".into()),
				Token::RParen,
				Token::RParen,
			]),
		);
	}

	fn tokenizing_cond() {
		assert_eq!(
			tokenize_string("cond".into()),
			Ok(vec![ Token::Keyword(Keyword::Cond) ]),
		);
		assert_eq!(
			tokenize_string("( cond 1 10 -3.5)".into()),
			Ok(vec![
				Token::LParen,
				Token::Keyword(Keyword::Cond),
				Token::Int(1),
				Token::Int(10),
				Token::Float(-3.5),
				Token::RParen,
			]),
		);
	}

	fn tokenizing_lambda() {
		assert_eq!(
			tokenize_string("lambda".into()),
			Ok(vec![ Token::Keyword(Keyword::Lambda) ]),
		);
		assert_eq!(
			tokenize_string("((let (f lambda () 10)) (f))".into()),
			Ok(vec![
				Token::LParen,
				Token::LParen,
				Token::Keyword(Keyword::Let),
				Token::LParen,
				Token::Ident("f".into()),
				Token::Keyword(Keyword::Lambda),
				Token::LParen,
				Token::RParen,
				Token::Int(10),
				Token::RParen,
				Token::RParen,
				Token::LParen,
				Token::Ident("f".into()),
				Token::RParen,
				Token::RParen,
			]),
		);
	}
}
