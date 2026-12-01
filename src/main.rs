mod tokenizer;

use std::io;
use tokenizer::tokenize_string;

fn main() -> Result<(), ()> {
	loop {
		let mut line = String::new();
		match io::stdin().read_line(&mut line) {
			Ok(_) => {}
			Err(_) => break
		}
		let tokens = tokenize_string(line).map_err(|_| ())?;

		for token in tokens {
			println!("{:?}", token);
		}
	}

	Ok(())
}
