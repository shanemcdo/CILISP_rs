use super::tokenizer::Token;

#[derive(PartialEq, Debug)]
pub enum Expression {
	Number(Number),
	Function { name: String, args: Vec<Expression> }

}

#[derive(PartialEq, Debug)]
pub enum Number {
	Int(i64),
	Float(f32),
}

pub enum ParseResult {
	Complete(Expression),
	Incomplete,
	Invalid,
}

pub fn parse_tokens(tokens: Vec<Token>) -> ParseResult {
	ParseResult::Invalid
}
