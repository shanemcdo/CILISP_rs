#[derive(PartialEq, Debug)]
pub enum Token {
	LParen,
	RParen,
	Ident(String),
	Sign(Sign),
	Int(i32),
	Float(f32),
}

#[derive(PartialEq, Debug)]
pub enum Sign { Plus, Minus }

enum State {
	Start,
	Ident,
	Int { negative: bool },
	Float { negative: bool },
}

struct Tokenizer {
	characters: Vec<char>,
	index: usize,
}

impl Tokenizer {
	fn get_character(self: &mut Self) -> Option<char> {
		if self.index >= self.characters.len() {
			return None;
		}
		let res =Some(self.characters[self.index]);
		self.index += 1;
		res
	}

	fn unget_character(self: &mut Self) {
		if self.index > 0 {
			self.index += 1;
		}
	}

	fn get_token(self: &mut Self) -> Result<Option<Token>, char> {
		let mut state = State::Start;
		while let Some(ch) = self.get_character() {
			match state {
				State::Start => match ch {
					'(' => return Ok(Some(Token::LParen)),
					')' => return Ok(Some(Token::RParen)),
					'-'|'+' => state = State::Int { negative: ch == '-' },
					' '|'\t'|'\n' => continue,
					_ => return Err(ch),
				}
				State::Ident => {unimplemented!()}
				State::Int { negative } => {unimplemented!()}
				State::Float {negative } => {unimplemented!()}
			}
		}
		Ok(None)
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

pub fn tokenize_string(s: String) -> Result<Vec<Token>, char> {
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
}
