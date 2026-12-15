mod tokenizer;
mod parser;
mod evaluator;

use std::io::{self, Write};
use tokenizer::tokenize_string;

use parser::{parse_tokens_index, ParseError};
use evaluator::eval_expression;

use clap::Parser;
use bumpalo::Bump;

#[derive(Debug, Parser)]
#[command(version, about)]
/// A tokenizer, parser, and interpreter for the CILISP programming language
struct Args {
	/// Whether or not to display tokens
	#[arg(short, long)]
	tokens: bool,

	/// Whether or not to display the nodes of the AST
	#[arg(short, long)]
	nodes: bool,

	/// Whether or not to display the nodes of the AST
	#[arg(short, long)]
	interpret: bool,
}

fn main() -> Result<(), ()> {
	let mut args = Args::parse();
	if !args.tokens && !args.nodes {
		args.interpret = true;
	}
	let mut tokens = vec![];
	let mut line_string = String::new();
	let bump = Bump::new();
	'outer: loop {
		print!("CILISP> ");
		io::stdout().flush().map_err(|_| ())?;
		if io::stdin().read_line(&mut line_string).is_err() {
			break;
		}
		let line_str = bump.alloc_str(&line_string);
		line_string.clear();
		let mut new_tokens = tokenize_string(line_str).map_err(|_| ())?;
		tokens.append(&mut new_tokens);

		if args.tokens {
			println!("Tokens:");
			for token in &tokens {
				println!("  {:?}", token);
			}
		}

		let mut index = 0;
		while !tokens.is_empty() {
			match parse_tokens_index(&tokens[..], &mut index) {
				Ok(expr) => {
					tokens.drain(..index);
					if args.nodes {
						println!("AST: {:?}", expr);
					}
					if args.interpret {
						match eval_expression(&expr) {
							Ok(num) => println!("Result: {:?}", num),
							Err(err) => {
								println!("Eval Error: {:?}", err);
								return Err(());
							}
						}
					}
				}
				// TODO: after evaluating program. Clear memory associated with it. It might be worth reverting bumpalo commit;
				Err(ParseError::Incomplete) => continue 'outer,
				Err(ParseError::Empty) => {},
				_ => return Err(()),
			}
		}
		tokens.clear();
	}

	Ok(())
}
