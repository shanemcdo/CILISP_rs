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

pub fn tokenize_string(s: String) -> Vec<Token> {
	vec![]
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
			vec![ Token::LParen ]
		);
		assert_eq!(
			tokenize_string(String::from("(")),
			vec![ Token::RParen ]
		);
		assert_eq!(
			tokenize_string(String::from("( )")),
			vec![ Token::LParen, Token::RParen ]
		);
	}
}
