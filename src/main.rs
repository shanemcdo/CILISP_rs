mod tokenizer;
mod parser;
mod evaluator;

use std::io::{self, Write};
use tokenizer::tokenize_string;

use parser::{parse_tokens_partial, ParseError};
use evaluator::eval_expression;

use structopt::StructOpt;

#[derive(Debug, StructOpt)]
#[structopt(
	name = "CILISP",
	about = "A tokenizer, parser, and interpreter for the CILISP language",
)]
struct Args {
	/// Whether or not to display tokens
	#[structopt(short, long)]
	tokens: bool,

	/// Whether or not to display the nodes of the AST
	#[structopt(short, long)]
	nodes: bool,

	/// Whether or not to display the nodes of the AST
	#[structopt(short, long)]
	interpret: bool,
}

fn main() -> Result<(), ()> {
	let mut args = Args::from_args();
	if !args.tokens && !args.nodes {
		args.interpret = true;
	}
	let mut line = String::new();
	let mut tokens = vec![];
	'outer: loop {
		print!("CILISP> ");
		io::stdout().flush().map_err(|_| ())?;
		match io::stdin().read_line(&mut line) {
			Ok(_) => {}
			Err(_) => break
		}
		let mut new_tokens = tokenize_string(&line).map_err(|_| ())?;
		tokens.append(&mut new_tokens);
		line.clear();

		if args.tokens {
			println!("Tokens:");
			for token in &tokens {
				println!("  {:?}", token);
			}
		}

		let mut t = &tokens[..];
		while !t.is_empty() {
			match parse_tokens_partial(&mut t) {
				Ok(expr) => {
					if args.nodes {
						println!("AST: {:?}", expr);
					}
					if args.interpret {
						match eval_expression(expr) {
							Ok(num) => println!("Result: {:?}", num),
							Err(err) => {
								println!("Eval Error: {:?}", err);
								return Err(());
							}
						}
					}
				}
				Err(ParseError::Incomplete) => continue 'outer,
				Err(ParseError::Empty) => {},
				_ => return Err(()),
			}
		}
		tokens.clear();
	}

	Ok(())
}
