#[derive(PartialEq, Debug)]
pub enum Token {
	LParen,
	RParen,
	Ident(String),
	Sign(Sign),
	Int(u32),
	Float(f32),
}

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
					Some('a'..='z' | 'A'..='Z' | '_') => {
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
					Some('a'..='z' | 'A'..='Z' | '_' | '0'..='9') => partial.push(ch.unwrap()),
					_ => {
						if ch.is_some() {
							self.unget_character();
						}
						return Ok(Some(Token::Ident(partial.iter().collect())));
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
		assert_eq!(Token::Ident(String::from("add")), Token::Ident(String::from("add")));
		assert_ne!(Token::Ident(String::from("add")), Token::Ident(String::from("sub")));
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
			tokenize_string(String::from("(")),
			Ok(vec![ Token::LParen ])
		);
		assert_eq!(
			tokenize_string(String::from(")")),
			Ok(vec![ Token::RParen ])
		);
		assert_eq!(
			tokenize_string(String::from("( )")),
			Ok(vec![ Token::LParen, Token::RParen ])
		);
	}

	#[test]
	fn tokenizing_sign() {
		assert_eq!(
			tokenize_string(String::from("-")),
			Ok(vec![ Token::Sign(Sign::Minus) ])
		);
		assert_eq!(
			tokenize_string(String::from("+")),
			Ok(vec![ Token::Sign(Sign::Plus) ])
		);
		assert_eq!(
			tokenize_string(String::from("+++")),
			Ok(vec![ Token::Sign(Sign::Plus), Token::Sign(Sign::Plus), Token::Sign(Sign::Plus) ])
		);
		assert_eq!(
			tokenize_string(String::from("---")),
			Ok(vec![ Token::Sign(Sign::Minus), Token::Sign(Sign::Minus), Token::Sign(Sign::Minus) ])
		);
		assert_eq!(
			tokenize_string(String::from("+-+-+-")),
			Ok(vec![ Token::Sign(Sign::Plus), Token::Sign(Sign::Minus), Token::Sign(Sign::Plus), Token::Sign(Sign::Minus), Token::Sign(Sign::Plus), Token::Sign(Sign::Minus) ])
		);
	}

	#[test]
	fn tokenizing_ident() {
		assert_eq!(
			tokenize_string(String::from("add")),
			Ok(vec![ Token::Ident(String::from("add")) ])
		);
		assert_eq!(
			tokenize_string(String::from("add sub div mult")),
			Ok(vec![
				Token::Ident(String::from("add")),
				Token::Ident(String::from("sub")),
				Token::Ident(String::from("div")),
				Token::Ident(String::from("mult")),
			])
		);
		assert_eq!(
			tokenize_string(String::from("abc def dsdlkasmldkamslkdml ghi")),
			Ok(vec![
				Token::Ident(String::from("abc")),
				Token::Ident(String::from("def")),
				Token::Ident(String::from("dsdlkasmldkamslkdml")),
				Token::Ident(String::from("ghi")),
			])
		);
		assert_eq!(
			tokenize_string(String::from("abc_123 abc_def exp2")),
			Ok(vec![
				Token::Ident(String::from("abc_123")),
				Token::Ident(String::from("abc_def")),
				Token::Ident(String::from("exp2")),
			])
		);
	}

	#[test]
	fn tokenizing_int() {
		assert_eq!(
			tokenize_string(String::from("1")),
			Ok(vec![ Token::Int(1) ])
		);
		assert_eq!(
			tokenize_string(String::from("1000000")),
			Ok(vec![ Token::Int(1_000_000) ])
		);
		assert_eq!(
			tokenize_string(String::from("1 2 213123123 3")),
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
			tokenize_string(String::from("1.0")),
			Ok(vec![ Token::Float(1.0) ])
		);
		assert_eq!(
			tokenize_string(String::from("1.5")),
			Ok(vec![ Token::Float(1.5) ])
		);
		assert_eq!(
			tokenize_string(String::from("1000000.0")),
			Ok(vec![ Token::Float(1_000_000.0) ])
		);
		assert_eq!(
			tokenize_string(String::from("1.0 2.5 213123123.1 3.333")),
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
			tokenize_string(String::from("(add 1 2 3)")),
			Ok(vec![
				Token::LParen,
				Token::Ident(String::from("add")),
				Token::Int(1),
				Token::Int(2),
				Token::Int(3),
				Token::RParen,
			])
		);
		assert_eq!(
			tokenize_string(String::from("(sub 3.5 2)")),
			Ok(vec![
				Token::LParen,
				Token::Ident(String::from("sub")),
				Token::Float(3.5),
				Token::Int(2),
				Token::RParen,
			])
		);
		assert_eq!(
			tokenize_string(String::from("(mult -2.5 3)")),
			Ok(vec![
				Token::LParen,
				Token::Ident(String::from("mult")),
				Token::Sign(Sign::Minus),
				Token::Float(2.5),
				Token::Int(3),
				Token::RParen,
			])
		);
	}
}
