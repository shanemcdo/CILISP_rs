use super::parser::{Expression, Number};

#[derive(PartialEq, Debug)]
pub enum EvalError {
	ArgCount,
	InvalidFunction,
	Math
}

pub type ExpressionResult = Result<Number, EvalError>;

pub fn eval_expression(expr: Expression) -> ExpressionResult {
	unimplemented!();
}

fn eval_function(expr: Expression) -> ExpressionResult {
	unimplemented!();
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn eval_number() {
		assert_eq!(
			eval_expression(Expression::Number(Number::from(10))),
			Ok(Number::from(10))
		);
	}

	// neg
	// unary
	// returns the negation of the operand
	// i.e. given x returns -x
	#[test]
	fn eval_neg() {
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("neg"),
				args: vec![ Expression::Number(Number::from(10)) ],
			}),
			Ok(Number::from(-10))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("neg"),
				args: vec![ Expression::Number(Number::from(0)) ],
			}),
			Ok(Number::from(0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("neg"),
				args: vec![ Expression::Number(Number::from(-5)) ],
			}),
			Ok(Number::from(5))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("neg"),
				args: vec![ Expression::Number(Number::from(2.5)) ],
			}),
			Ok(Number::from(-2.5))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("neg"),
				args: vec![ Expression::Number(Number::from(0.0)) ],
			}),
			Ok(Number::from(0.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("neg"),
				args: vec![ Expression::Number(Number::from(-3.1)) ],
			}),
			Ok(Number::from(3.1))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("neg"),
				args: vec![ ],
			}),
			Err(EvalError::ArgCount)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("neg"),
				args: vec![
					Expression::Number(Number::from(-3.1)),
					Expression::Number(Number::from(3)),
				],
			}),
			Err(EvalError::ArgCount)
		);
	}

	// abs
	// unary
	// returns the absolute value of the operand
	#[test]
	fn eval_abs() {
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("abs"),
				args: vec![ Expression::Number(Number::from(10)) ],
			}),
			Ok(Number::from(10))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("abs"),
				args: vec![ Expression::Number(Number::from(0)) ],
			}),
			Ok(Number::from(0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("abs"),
				args: vec![ Expression::Number(Number::from(-5)) ],
			}),
			Ok(Number::from(5))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("abs"),
				args: vec![ Expression::Number(Number::from(2.5)) ],
			}),
			Ok(Number::from(2.5))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("abs"),
				args: vec![ Expression::Number(Number::from(0.0)) ],
			}),
			Ok(Number::from(0.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("abs"),
				args: vec![ Expression::Number(Number::from(-3.1)) ],
			}),
			Ok(Number::from(3.1))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("abs"),
				args: vec![ ],
			}),
			Err(EvalError::ArgCount)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("abs"),
				args: vec![
					Expression::Number(Number::from(-3.1)),
					Expression::Number(Number::from(3)),
				],
			}),
			Err(EvalError::ArgCount)
		);
	}

	// add
	// n-ary
	// returns the sum of its operands
	// return type depends on input types
	// if given no inputs, prints warning and returns 0 as an integer
	#[test]
	fn eval_add() {
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("add"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
				],
			}),
			Ok(Number::from(3))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("add"),
				args: vec![
					Expression::Number(Number::from(-1)),
					Expression::Number(Number::from(5)),
				],
			}),
			Ok(Number::from(4))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("add"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4)),
				],
			}),
			Ok(Number::from(10))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("add"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4.0)),
				],
			}),
			Ok(Number::from(10.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("add"),
				args: vec![
					Expression::Number(Number::from(-3.1)),
					Expression::Number(Number::from(3)),
				],
			}),
			Ok(Number::from(-0.1))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("add"),
				args: vec![
					Expression::Number(Number::from(1)),
				],
			}),
			Ok(Number::from(1.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("add"),
				args: vec![
				],
			}),
			Ok(Number::from(0))
		);
	}

	// sub
	// binary
	// returns result of subtracting second operand from first operand
	// return type depends on operand types
	#[test]
	fn eval_sub() {
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sub"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
				],
			}),
			Ok(Number::from(3))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sub"),
				args: vec![
					Expression::Number(Number::from(-1)),
					Expression::Number(Number::from(5)),
				],
			}),
			Ok(Number::from(4))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sub"),
				args: vec![
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4)),
				],
			}),
			Ok(Number::from(10))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sub"),
				args: vec![
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4.0)),
				],
			}),
			Ok(Number::from(10.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sub"),
				args: vec![
					Expression::Number(Number::from(-3.1)),
					Expression::Number(Number::from(3)),
				],
			}),
			Ok(Number::from(-0.1))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sub"),
				args: vec![ ],
			}),
			Err(EvalError::ArgCount)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sub"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(3)),
				],
			}),
			Err(EvalError::ArgCount)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sub"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4)),
					Expression::Number(Number::from(5)),
					Expression::Number(Number::from(6)),
				],
			}),
			Err(EvalError::ArgCount)
		);
	}

	// mult
	// n-ary
	//
	// returns the product of the operands
	// return type depends on operand types
	// if given no inputs, prints warning and returns 1 as an integer
	#[test]
	fn eval_mult() {
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("mult"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
				],
			}),
			Ok(Number::from(2))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("mult"),
				args: vec![
					Expression::Number(Number::from(-1)),
					Expression::Number(Number::from(5)),
				],
			}),
			Ok(Number::from(-5))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("mult"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4)),
				],
			}),
			Ok(Number::from(24))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("mult"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4.0)),
				],
			}),
			Ok(Number::from(24.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("mult"),
				args: vec![
					Expression::Number(Number::from(-3.1)),
					Expression::Number(Number::from(3)),
				],
			}),
			Ok(Number::from(-9.3))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("mult"),
				args: vec![
				],
			}),
			Ok(Number::from(1))
		);
	}

	// div
	// binary
	// returns the result of division of the first operand by second operand
	// return type depends on operand types
	// int division if done with 2 integers
	#[test]
	fn eval_div() {
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("div"),
				args: vec![
					Expression::Number(Number::from(4)),
					Expression::Number(Number::from(2)),
				],
			}),
			Ok(Number::from(2))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("div"),
				args: vec![
					Expression::Number(Number::from(-9)),
					Expression::Number(Number::from(3)),
				],
			}),
			Ok(Number::from(-3))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("div"),
				args: vec![
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4)),
				],
			}),
			Ok(Number::from(-1))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("div"),
				args: vec![
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4.0)),
				],
			}),
			Ok(Number::from(0.75))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("div"),
				args: vec![
					Expression::Number(Number::from(-6.0)),
					Expression::Number(Number::from(3)),
				],
			}),
			Ok(Number::from(-2.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("div"),
				args: vec![ ],
			}),
			Err(EvalError::ArgCount)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("div"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(3)),
				],
			}),
			Err(EvalError::ArgCount)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("div"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4)),
					Expression::Number(Number::from(5)),
					Expression::Number(Number::from(6)),
				],
			}),
			Err(EvalError::ArgCount)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("div"),
				args: vec![
					Expression::Number(Number::from(4)),
					Expression::Number(Number::from(0)),
				],
			}),
			Err(EvalError::Math)
		);
	}

	// remainder
	// binary (a and b input)
	// returns an r such that:
	// a = q * b + r
	// q is an integer
	// 0 <= r < | b |
	#[test]
	fn eval_remainder() {
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("remainder"),
				args: vec![
					Expression::Number(Number::from(4)),
					Expression::Number(Number::from(2)),
				],
			}),
			Ok(Number::from(0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("remainder"),
				args: vec![
					Expression::Number(Number::from(-8)),
					Expression::Number(Number::from(3)),
				],
			}),
			Ok(Number::from(1))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("remainder"),
				args: vec![
					Expression::Number(Number::from(8)),
					Expression::Number(Number::from(3)),
				],
			}),
			Ok(Number::from(2))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("remainder"),
				args: vec![
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4)),
				],
			}),
			Ok(Number::from(3))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("remainder"),
				args: vec![
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4.0)),
				],
			}),
			Ok(Number::from(3.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("remainder"),
				args: vec![
					Expression::Number(Number::from(6.0)),
					Expression::Number(Number::from(3)),
				],
			}),
			Ok(Number::from(0.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("remainder"),
				args: vec![ ],
			}),
			Err(EvalError::ArgCount)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("remainder"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(3)),
				],
			}),
			Err(EvalError::ArgCount)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("remainder"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4)),
					Expression::Number(Number::from(5)),
					Expression::Number(Number::from(6)),
				],
			}),
			Err(EvalError::ArgCount)
		);
	}

	// exp
	// unary
	// returns e raised to the specified power
	// always returns a double
	#[test]
	fn eval_exp() {
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("exp"),
				args: vec![ Expression::Number(Number::from(10)) ],
			}),
			Ok(Number::from(22026.465794806718))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("exp"),
				args: vec![ Expression::Number(Number::from(0)) ],
			}),
			Ok(Number::from(1.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("exp"),
				args: vec![ Expression::Number(Number::from(-5)) ],
			}),
			Ok(Number::from(0.006737946999085467))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("exp"),
				args: vec![ Expression::Number(Number::from(2.5)) ],
			}),
			Ok(Number::from(12.18249396070))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("exp"),
				args: vec![ Expression::Number(Number::from(0.0)) ],
			}),
			Ok(Number::from(1.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("exp"),
				args: vec![ Expression::Number(Number::from(-3.1)) ],
			}),
			Ok(Number::from(0.0450492023935578))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("exp"),
				args: vec![ ],
			}),
			Err(EvalError::ArgCount)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("exp"),
				args: vec![
					Expression::Number(Number::from(-3.1)),
					Expression::Number(Number::from(3)),
				],
			}),
			Err(EvalError::ArgCount)
		);
	}

	// exp2
	// unary
	// returns 2 raised to the specified power
	// if operand is negative, return type is always double
	// otherwise, return type depends on operand type
	#[test]
	fn eval_exp2() {
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("exp2"),
				args: vec![ Expression::Number(Number::from(10)) ],
			}),
			Ok(Number::from(1024.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("exp2"),
				args: vec![ Expression::Number(Number::from(0)) ],
			}),
			Ok(Number::from(1.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("exp2"),
				args: vec![ Expression::Number(Number::from(-5)) ],
			}),
			Ok(Number::from(0.03125))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("exp2"),
				args: vec![ Expression::Number(Number::from(2.5)) ],
			}),
			Ok(Number::from(5.656854249492381))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("exp2"),
				args: vec![ Expression::Number(Number::from(0.0)) ],
			}),
			Ok(Number::from(1.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("exp2"),
				args: vec![ Expression::Number(Number::from(-3.1)) ],
			}),
			Ok(Number::from(0.11662912394210093))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("exp2"),
				args: vec![ ],
			}),
			Err(EvalError::ArgCount)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("exp2"),
				args: vec![
					Expression::Number(Number::from(-3.1)),
					Expression::Number(Number::from(3)),
				],
			}),
			Err(EvalError::ArgCount)
		);
	}

	// pow
	// binary
	// returns first operand raised to power of second operand
	// return type depends on operand types
	#[test]
	fn eval_pow() {
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("pow"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
				],
			}),
			Ok(Number::from(1))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("pow"),
				args: vec![
					Expression::Number(Number::from(-1)),
					Expression::Number(Number::from(5)),
				],
			}),
			Ok(Number::from(-1))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("pow"),
				args: vec![
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4)),
				],
			}),
			Ok(Number::from(81))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("pow"),
				args: vec![
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4.0)),
				],
			}),
			Ok(Number::from(81.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("pow"),
				args: vec![
					Expression::Number(Number::from(-3.1)),
					Expression::Number(Number::from(3)),
				],
			}),
			Ok(Number::from(-29.791))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("pow"),
				args: vec![ ],
			}),
			Err(EvalError::ArgCount)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("pow"),
				args: vec![
					Expression::Number(Number::from(1)),
				],
			}),
			Err(EvalError::ArgCount)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("pow"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(3)),
				],
			}),
			Err(EvalError::ArgCount)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("pow"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4)),
					Expression::Number(Number::from(5)),
					Expression::Number(Number::from(6)),
				],
			}),
			Err(EvalError::ArgCount)
		);
	}

	// log
	// unary
	// returns natural log of operand
	// always returns a double
	#[test]
	fn eval_log() {
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("log"),
				args: vec![ Expression::Number(Number::from(10)) ],
			}),
			Ok(Number::from(2.302585092994046))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("log"),
				args: vec![ Expression::Number(Number::from(0)) ],
			}),
			Err(EvalError::Math)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("log"),
				args: vec![ Expression::Number(Number::from(-5)) ],
			}),
			Ok(Number::from(0.03125))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("log"),
				args: vec![ Expression::Number(Number::from(2.5)) ],
			}),
			Ok(Number::from(5.656854249492381))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("log"),
				args: vec![ Expression::Number(Number::from(0.0)) ],
			}),
			Ok(Number::from(1.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("log"),
				args: vec![ Expression::Number(Number::from(-3.1)) ],
			}),
			Ok(Number::from(0.11662912394210093))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("log"),
				args: vec![ ],
			}),
			Err(EvalError::ArgCount)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("log"),
				args: vec![
					Expression::Number(Number::from(-3.1)),
					Expression::Number(Number::from(3)),
				],
			}),
			Err(EvalError::ArgCount)
		);
	}

	// sqrt
	// unary
	// returns the square root of the operand
	// always returns a double
	#[test]
	fn eval_sqrt() {
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sqrt"),
				args: vec![ Expression::Number(Number::from(16)) ],
			}),
			Ok(Number::from(4.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sqrt"),
				args: vec![ Expression::Number(Number::from(10)) ],
			}),
			Ok(Number::from(3.1622776601683795))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sqrt"),
				args: vec![ Expression::Number(Number::from(0)) ],
			}),
			Ok(Number::from(0.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sqrt"),
				args: vec![ Expression::Number(Number::from(-5)) ],
			}),
			Err(EvalError::Math)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sqrt"),
				args: vec![ Expression::Number(Number::from(2.5)) ],
			}),
			Ok(Number::from(1.5811388300841898))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sqrt"),
				args: vec![ Expression::Number(Number::from(0.0)) ],
			}),
			Ok(Number::from(0.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sqrt"),
				args: vec![ Expression::Number(Number::from(-3.1)) ],
			}),
			Err(EvalError::Math)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sqrt"),
				args: vec![ ],
			}),
			Err(EvalError::ArgCount)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sqrt"),
				args: vec![
					Expression::Number(Number::from(-3.1)),
					Expression::Number(Number::from(3)),
				],
			}),
			Err(EvalError::ArgCount)
		);
	}

	// cbrt
	// unary
	// returns the cube root of the input
	// always returns a double
	#[test]
	fn eval_cbrt() {
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("cbrt"),
				args: vec![ Expression::Number(Number::from(8)) ],
			}),
			Ok(Number::from(2.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("cbrt"),
				args: vec![ Expression::Number(Number::from(10)) ],
			}),
			Ok(Number::from(2.154434690031884))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("cbrt"),
				args: vec![ Expression::Number(Number::from(0)) ],
			}),
			Ok(Number::from(0.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("cbrt"),
				args: vec![ Expression::Number(Number::from(-5)) ],
			}),
			Err(EvalError::Math)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("cbrt"),
				args: vec![ Expression::Number(Number::from(2.5)) ],
			}),
			Ok(Number::from(1.3572088082974534))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("cbrt"),
				args: vec![ Expression::Number(Number::from(0.0)) ],
			}),
			Ok(Number::from(0.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("cbrt"),
				args: vec![ Expression::Number(Number::from(-3.1)) ],
			}),
			Err(EvalError::Math)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("cbrt"),
				args: vec![ ],
			}),
			Err(EvalError::ArgCount)
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("cbrt"),
				args: vec![
					Expression::Number(Number::from(-3.1)),
					Expression::Number(Number::from(3)),
				],
			}),
			Err(EvalError::ArgCount)
		);
	}

	// hypot
	// n-ary
	// returns the square root of the sum of squares of operands
	// if given no inputs, prints a warning and returns 0
	// always returns a double
	// math.h's hypot only take 2 arguments; you'll need to build this by hand
	#[test]
	fn eval_hypot() {
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("hypot"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
				],
			}),
			Ok(Number::from(2.23606797749979))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("hypot"),
				args: vec![
					Expression::Number(Number::from(-1)),
					Expression::Number(Number::from(5)),
				],
			}),
			Ok(Number::from(5.0990195135927845))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("hypot"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4)),
				],
			}),
			Ok(Number::from(5.477225575051661))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("hypot"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4.0)),
				],
			}),
			Ok(Number::from(5.477225575051661))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("hypot"),
				args: vec![
					Expression::Number(Number::from(-3.1)),
					Expression::Number(Number::from(3)),
				],
			}),
			Ok(Number::from(4.313930922024598))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("hypot"),
				args: vec![
					Expression::Number(Number::from(1)),
				],
			}),
			Ok(Number::from(1.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("hypot"),
				args: vec![
				],
			}),
			Ok(Number::from(0.0))
		);
	}

	// max
	// n-ary
	// returns maximum value among the operands
	// return type is the type of the maximum operand
	// if given no operands, prints a warning and returns nan
	#[test]
	fn eval_max() {
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("max"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
				],
			}),
			Ok(Number::from(2))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("max"),
				args: vec![
					Expression::Number(Number::from(-1)),
					Expression::Number(Number::from(5)),
				],
			}),
			Ok(Number::from(5))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("max"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4)),
				],
			}),
			Ok(Number::from(4))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("max"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4.0)),
				],
			}),
			Ok(Number::from(4.0))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("max"),
				args: vec![
					Expression::Number(Number::from(-3.1)),
					Expression::Number(Number::from(3)),
				],
			}),
			Ok(Number::from(3))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("max"),
				args: vec![
					Expression::Number(Number::from(1)),
				],
			}),
			Ok(Number::from(1))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("max"),
				args: vec![
				],
			}),
			Err(EvalError::ArgCount)
		);
	}

	// min
	// n-ary
	// returns minimum value among the operands
	// return type is the type of the minimum operand
	// if given no operands, prints a warning and returns nan
	#[test]
	fn eval_min() {
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("min"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
				],
			}),
			Ok(Number::from(1))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("min"),
				args: vec![
					Expression::Number(Number::from(-1)),
					Expression::Number(Number::from(5)),
				],
			}),
			Ok(Number::from(-1))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("min"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4)),
				],
			}),
			Ok(Number::from(1))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("min"),
				args: vec![
					Expression::Number(Number::from(1)),
					Expression::Number(Number::from(2)),
					Expression::Number(Number::from(3)),
					Expression::Number(Number::from(4.0)),
				],
			}),
			Ok(Number::from(1))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("min"),
				args: vec![
					Expression::Number(Number::from(-3.1)),
					Expression::Number(Number::from(3)),
				],
			}),
			Ok(Number::from(-3.1))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("min"),
				args: vec![
					Expression::Number(Number::from(1)),
				],
			}),
			Ok(Number::from(1))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("min"),
				args: vec![
				],
			}),
			Err(EvalError::ArgCount)
		);
	}

	#[test]
	fn eval_nested() {
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("add"),
				args: vec![
					Expression::Number(Number::from(5)),
					Expression::Function {
						name: String::from("mult"),
						args: vec![
							Expression::Number(Number::from(2)),
							Expression::Number(Number::from(4)),
						],
					},
				],
			}),
			Ok(Number::from(14))
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sub"),
				args: vec![
					Expression::Number(Number::from(100.0)),
					Expression::Function {
						name: String::from("pow"),
						args: vec![
							Expression::Number(Number::from(2)),
							Expression::Number(Number::from(6)),
						],
					},
				],
			}),
			Ok(Number::from(36.0))
		);
	}

	#[test]
	fn eval_invalid_function_name() {
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("def_12314"),
				args: vec![ ],
			}),
			Err(EvalError::InvalidFunction),
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("abc"),
				args: vec![ ],
			}),
			Err(EvalError::InvalidFunction),
		);
		assert_eq!(
			eval_expression(Expression::Function {
				name: String::from("sub2"),
				args: vec![ ],
			}),
			Err(EvalError::InvalidFunction),
		);
	}

	#[test]
	fn random_looping_tests() {
		for _ in 0..=10000 {
			let int_a: i64 = rand::random();
			let int_b: i64 = rand::random();
			let int_c: i64 = rand::random();
			let int_d: i64 = rand::random();
			let float_a: f32 = rand::random();
			let float_b: f32 = rand::random();
			let float_c: f32 = rand::random();
			let float_d: f32 = rand::random();

			
			// neg
			assert_eq!(
				eval_expression(Expression::Function {
					name: String::from("neg"),
					args: vec![
						Expression::Number(Number::from(int_a)),
					]
				}),
				Ok(Number::from(-int_a))
			);
			// abs
			// add
			// sub
			// mult
			// div
			// remainder
			// exp
			// exp2
			// pow
			// log
			// sqrt
			// hypot
			// max
			// min
		}
	}

}
