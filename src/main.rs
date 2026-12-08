mod tokenizer;
mod parser;
mod evaluator;

use std::io;
use tokenizer::tokenize_string;

use parser::{parse_tokens, ParseError};
use evaluator::eval_expression;

fn main() -> Result<(), ()> {
	println!("{}", 85_f32.exp());
	loop {
		let mut line = String::new();
		match io::stdin().read_line(&mut line) {
			Ok(_) => {}
			Err(_) => break
		}
		let tokens = tokenize_string(line).map_err(|_| ())?;

		println!("Tokens:");
		for token in &tokens {
			println!("  {:?}", token);
		}

		match parse_tokens(tokens) {
			Ok(expr) => {
				println!("AST: {:?}", expr);
				match eval_expression(expr) {
					Ok(num) => println!("Result: {:?}", num),
					Err(err) => {
						println!("Error: {:?}", err);
						return Err(());
					}
				}
			}
			Err(ParseError::Empty) => {},
			_ => return Err(()),
		}
	}

	Ok(())
}
