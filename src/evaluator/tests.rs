use super::*;

#[test]
fn eval_number() {
	assert_eq!(
		eval_expression(&10.into()),
		Ok(10.into())
	);
	assert_eq!(
		eval_expression(&3.5.into()),
		Ok(3.5.into())
	);
	assert_eq!(
		eval_expression(&300.9.into()),
		Ok(300.9.into())
	);
	assert_eq!(
		eval_expression(&(-300.9).into()),
		Ok((-300.9).into())
	);
}

// neg
// unary
// returns the negation of the operand
// i.e. given x returns -x
#[test]
fn eval_neg() {
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "neg".into(),
			args: vec![ 10.into() ],
		}),
		Ok((-10).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "neg".into(),
			args: vec![ 0.into() ],
		}),
		Ok(0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "neg".into(),
			args: vec![ (-5).into() ],
		}),
		Ok(5.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "neg".into(),
			args: vec![ 2.5.into() ],
		}),
		Ok((-2.5).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "neg".into(),
			args: vec![ 0.0.into() ],
		}),
		Ok(0.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "neg".into(),
			args: vec![ (-3.1).into() ],
		}),
		Ok(3.1.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "neg".into(),
			args: vec![ ],
		}),
		Err(EvalError::ArgCount)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "neg".into(),
			args: vec![
				(-3.1).into(),
				3.into(),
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
		eval_expression(&Expression::Function {
			name: "abs".into(),
			args: vec![ 10.into() ],
		}),
		Ok(10.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "abs".into(),
			args: vec![ 0.into() ],
		}),
		Ok(0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "abs".into(),
			args: vec![ (-5).into() ],
		}),
		Ok(5.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "abs".into(),
			args: vec![ 2.5.into() ],
		}),
		Ok(2.5.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "abs".into(),
			args: vec![ 0.0.into() ],
		}),
		Ok(0.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "abs".into(),
			args: vec![ (-3.1).into() ],
		}),
		Ok(3.1.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "abs".into(),
			args: vec![ ],
		}),
		Err(EvalError::ArgCount)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "abs".into(),
			args: vec![
				(-3.1).into(),
				3.into(),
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
		eval_expression(&Expression::Function {
			name: "add".into(),
			args: vec![
				1.into(),
				2.into(),
			],
		}),
		Ok(3.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "add".into(),
			args: vec![
				(-1).into(),
				5.into(),
			],
		}),
		Ok(4.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "add".into(),
			args: vec![
				1.into(),
				2.into(),
				3.into(),
				4.into(),
			],
		}),
		Ok(10.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "add".into(),
			args: vec![
				1.into(),
				2.into(),
				3.into(),
				4.0.into(),
			],
		}),
		Ok(10.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "add".into(),
			args: vec![
				(-3.1).into(),
				3.into(),
			],
		}),
		Ok((-0.1).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "add".into(),
			args: vec![
				1.into(),
			],
		}),
		Ok(1.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "add".into(),
			args: vec![
			],
		}),
		Ok(0.into())
	);
}

// sub
// binary
// returns result of subtracting second operand from first operand
// return type depends on operand types
#[test]
fn eval_sub() {
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "sub".into(),
			args: vec![
				1.into(),
				2.into(),
			],
		}),
		Ok((-1).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "sub".into(),
			args: vec![
				(-1).into(),
				5.into(),
			],
		}),
		Ok((-6).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "sub".into(),
			args: vec![
				3.into(),
				4.into(),
			],
		}),
		Ok((-1).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "sub".into(),
			args: vec![
				3.into(),
				4.0.into(),
			],
		}),
		Ok((-1.0).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "sub".into(),
			args: vec![
				(-3.1).into(),
				3.into(),
			],
		}),
		Ok((-6.1).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "sub".into(),
			args: vec![ ],
		}),
		Err(EvalError::ArgCount)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "sub".into(),
			args: vec![
				1.into(),
				2.into(),
				3.into(),
			],
		}),
		Err(EvalError::ArgCount)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "sub".into(),
			args: vec![
				1.into(),
				2.into(),
				3.into(),
				4.into(),
				5.into(),
				6.into(),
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
		eval_expression(&Expression::Function {
			name: "mult".into(),
			args: vec![
				1.into(),
				2.into(),
			],
		}),
		Ok(2.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "mult".into(),
			args: vec![
				(-1).into(),
				5.into(),
			],
		}),
		Ok((-5).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "mult".into(),
			args: vec![
				1.into(),
				2.into(),
				3.into(),
				4.into(),
			],
		}),
		Ok(24.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "mult".into(),
			args: vec![
				1.into(),
				2.into(),
				3.into(),
				4.0.into(),
			],
		}),
		Ok(24.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "mult".into(),
			args: vec![
				(-3.1).into(),
				3.into(),
			],
		}),
		Ok((-9.3).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "mult".into(),
			args: vec![
			],
		}),
		Ok(1.into())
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
		eval_expression(&Expression::Function {
			name: "div".into(),
			args: vec![
				4.into(),
				2.into(),
			],
		}),
		Ok(2.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "div".into(),
			args: vec![
				(-9).into(),
				3.into(),
			],
		}),
		Ok((-3).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "div".into(),
			args: vec![
				3.into(),
				4.into(),
			],
		}),
		Ok(0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "div".into(),
			args: vec![
				3.into(),
				4.0.into(),
			],
		}),
		Ok(0.75.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "div".into(),
			args: vec![
				(-6.0).into(),
				3.into(),
			],
		}),
		Ok((-2.0).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "div".into(),
			args: vec![ ],
		}),
		Err(EvalError::ArgCount)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "div".into(),
			args: vec![
				1.into(),
				2.into(),
				3.into(),
			],
		}),
		Err(EvalError::ArgCount)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "div".into(),
			args: vec![
				1.into(),
				2.into(),
				3.into(),
				4.into(),
				5.into(),
				6.into(),
			],
		}),
		Err(EvalError::ArgCount)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "div".into(),
			args: vec![
				4.into(),
				0.into(),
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
		eval_expression(&Expression::Function {
			name: "remainder".into(),
			args: vec![
				4.into(),
				2.into(),
			],
		}),
		Ok(0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "remainder".into(),
			args: vec![
				(-8).into(),
				3.into(),
			],
		}),
		// python gets a different answer but whatever
		Ok((-8 % 3).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "remainder".into(),
			args: vec![
				8.into(),
				3.into(),
			],
		}),
		Ok(2.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "remainder".into(),
			args: vec![
				3.into(),
				4.into(),
			],
		}),
		Ok(3.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "remainder".into(),
			args: vec![
				3.into(),
				4.0.into(),
			],
		}),
		Ok(3.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "remainder".into(),
			args: vec![
				6.0.into(),
				3.into(),
			],
		}),
		Ok(0.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "remainder".into(),
			args: vec![ ],
		}),
		Err(EvalError::ArgCount)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "remainder".into(),
			args: vec![
				1.into(),
				2.into(),
				3.into(),
			],
		}),
		Err(EvalError::ArgCount)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "remainder".into(),
			args: vec![
				1.into(),
				2.into(),
				3.into(),
				4.into(),
				5.into(),
				6.into(),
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
		eval_expression(&Expression::Function {
			name: "exp".into(),
			args: vec![ 10.into() ],
		}),
		Ok(22_026.465.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "exp".into(),
			args: vec![ 0.into() ],
		}),
		Ok(1.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "exp".into(),
			args: vec![ (-5).into() ],
		}),
		Ok(0.006_737_947.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "exp".into(),
			args: vec![ 2.5.into() ],
		}),
		Ok(12.182_494.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "exp".into(),
			args: vec![ 0.0.into() ],
		}),
		Ok(1.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "exp".into(),
			args: vec![ (-3.1).into() ],
		}),
		Ok(0.045_049_2.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "exp".into(),
			args: vec![ ],
		}),
		Err(EvalError::ArgCount)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "exp".into(),
			args: vec![
				(-3.1).into(),
				3.into(),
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
		eval_expression(&Expression::Function {
			name: "exp2".into(),
			args: vec![ 10.into() ],
		}),
		Ok(1024.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "exp2".into(),
			args: vec![ 0.into() ],
		}),
		Ok(1.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "exp2".into(),
			args: vec![ (-5).into() ],
		}),
		Ok(0.03125.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "exp2".into(),
			args: vec![ 2.5.into() ],
		}),
		Ok(5.656_854.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "exp2".into(),
			args: vec![ 0.0.into() ],
		}),
		Ok(1.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "exp2".into(),
			args: vec![ (-3.1).into() ],
		}),
		Ok(0.116_629_12.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "exp2".into(),
			args: vec![ ],
		}),
		Err(EvalError::ArgCount)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "exp2".into(),
			args: vec![
				(-3.1).into(),
				3.into(),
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
		eval_expression(&Expression::Function {
			name: "pow".into(),
			args: vec![
				1.into(),
				2.into(),
			],
		}),
		Ok(1.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "pow".into(),
			args: vec![
				(-1).into(),
				5.into(),
			],
		}),
		Ok((-1).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "pow".into(),
			args: vec![
				3.into(),
				4.into(),
			],
		}),
		Ok(81.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "pow".into(),
			args: vec![
				3.into(),
				4.0.into(),
			],
		}),
		Ok(81.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "pow".into(),
			args: vec![
				(-3.1).into(),
				3.into(),
			],
		}),
		Ok((-29.790997).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "pow".into(),
			args: vec![ ],
		}),
		Err(EvalError::ArgCount)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "pow".into(),
			args: vec![
				1.into(),
			],
		}),
		Err(EvalError::ArgCount)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "pow".into(),
			args: vec![
				1.into(),
				2.into(),
				3.into(),
			],
		}),
		Err(EvalError::ArgCount)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "pow".into(),
			args: vec![
				1.into(),
				2.into(),
				3.into(),
				4.into(),
				5.into(),
				6.into(),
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
		eval_expression(&Expression::Function {
			name: "log".into(),
			args: vec![ 10.into() ],
		}),
		Ok(core::f32::consts::LN_10.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "log".into(),
			args: vec![ 0.into() ],
		}),
		Err(EvalError::Math)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "log".into(),
			args: vec![ (-5).into() ],
		}),
		Err(EvalError::Math)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "log".into(),
			args: vec![ 2.5.into() ],
		}),
		Ok(0.916_290_76.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "log".into(),
			args: vec![ 0.0.into() ],
		}),
		Err(EvalError::Math)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "log".into(),
			args: vec![ (-3.1).into() ],
		}),
		Err(EvalError::Math)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "log".into(),
			args: vec![ ],
		}),
		Err(EvalError::ArgCount)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "log".into(),
			args: vec![
				(-3.1).into(),
				3.into(),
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
		eval_expression(&Expression::Function {
			name: "sqrt".into(),
			args: vec![ 16.into() ],
		}),
		Ok(4.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "sqrt".into(),
			args: vec![ 10.into() ],
		}),
		Ok(3.162_277_7.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "sqrt".into(),
			args: vec![ 0.into() ],
		}),
		Ok(0.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "sqrt".into(),
			args: vec![(-5).into() ],
		}),
		Err(EvalError::Math)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "sqrt".into(),
			args: vec![ 2.5.into() ],
		}),
		Ok(1.581_138_8.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "sqrt".into(),
			args: vec![ 0.0.into() ],
		}),
		Ok(0.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "sqrt".into(),
			args: vec![(-3.1).into() ],
		}),
		Err(EvalError::Math)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "sqrt".into(),
			args: vec![ ],
		}),
		Err(EvalError::ArgCount)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "sqrt".into(),
			args: vec![
				(-3.1).into(),
				3.into(),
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
		eval_expression(&Expression::Function {
			name: "cbrt".into(),
			args: vec![ 8.into() ],
		}),
		Ok(2.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "cbrt".into(),
			args: vec![ 10.into() ],
		}),
		Ok(2.154_434_7.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "cbrt".into(),
			args: vec![ 0.into() ],
		}),
		Ok(0.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "cbrt".into(),
			args: vec![(-5).into() ],
		}),
		Ok((-1.70997).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "cbrt".into(),
			args: vec![ 2.5.into() ],
		}),
		Ok(1.357_208_8.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "cbrt".into(),
			args: vec![ 0.0.into() ],
		}),
		Ok(0.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "cbrt".into(),
			args: vec![(-3.1).into() ],
		}),
		Ok((-1.458099).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "cbrt".into(),
			args: vec![ ],
		}),
		Err(EvalError::ArgCount)
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "cbrt".into(),
			args: vec![
				(-3.1).into(),
				3.into(),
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
		eval_expression(&Expression::Function {
			name: "hypot".into(),
			args: vec![
				1.into(),
				2.into(),
			],
		}),
		Ok(2.236_068.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "hypot".into(),
			args: vec![
				(-1).into(),
				5.into(),
			],
		}),
		Ok(5.099_019_5.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "hypot".into(),
			args: vec![
				1.into(),
				2.into(),
				3.into(),
				4.into(),
			],
		}),
		Ok(5.477_226.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "hypot".into(),
			args: vec![
				1.into(),
				2.into(),
				3.into(),
				4.0.into(),
			],
		}),
		Ok(5.477_226.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "hypot".into(),
			args: vec![
				(-3.1).into(),
				3.into(),
			],
		}),
		Ok(4.313_931.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "hypot".into(),
			args: vec![
				1.into(),
			],
		}),
		Ok(1.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "hypot".into(),
			args: vec![
			],
		}),
		Ok(0.0.into())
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
		eval_expression(&Expression::Function {
			name: "max".into(),
			args: vec![
				1.into(),
				2.into(),
			],
		}),
		Ok(2.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "max".into(),
			args: vec![
				(-1).into(),
				5.into(),
			],
		}),
		Ok(5.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "max".into(),
			args: vec![
				1.into(),
				2.into(),
				3.into(),
				4.into(),
			],
		}),
		Ok(4.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "max".into(),
			args: vec![
				1.into(),
				2.into(),
				3.into(),
				4.0.into(),
			],
		}),
		Ok(4.0.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "max".into(),
			args: vec![
				(-3.1).into(),
				3.into(),
			],
		}),
		Ok(3.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "max".into(),
			args: vec![
				1.into(),
			],
		}),
		Ok(1.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "max".into(),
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
		eval_expression(&Expression::Function {
			name: "min".into(),
			args: vec![
				1.into(),
				2.into(),
			],
		}),
		Ok(1.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "min".into(),
			args: vec![
				(-1).into(),
				5.into(),
			],
		}),
		Ok((-1).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "min".into(),
			args: vec![
				1.into(),
				2.into(),
				3.into(),
				4.into(),
			],
		}),
		Ok(1.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "min".into(),
			args: vec![
				1.into(),
				2.into(),
				3.into(),
				4.0.into(),
			],
		}),
		Ok(1.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "min".into(),
			args: vec![
				(-3.1).into(),
				3.into(),
			],
		}),
		Ok((-3.1).into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "min".into(),
			args: vec![
				1.into(),
			],
		}),
		Ok(1.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "min".into(),
			args: vec![
			],
		}),
		Err(EvalError::ArgCount)
	);
}

#[test]
fn eval_nested() {
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "add".into(),
			args: vec![
				5.into(),
				Expression::Function {
					name: "mult".into(),
					args: vec![
						2.into(),
						4.into(),
					],
				},
			],
		}),
		Ok(13.into())
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "sub".into(),
			args: vec![
				100.0.into(),
				Expression::Function {
					name: "pow".into(),
					args: vec![
						2.into(),
						6.into(),
					],
				},
			],
		}),
		Ok(36.0.into())
	);
}

#[test]
fn eval_invalid_function_name() {
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "def_12314".into(),
			args: vec![ ],
		}),
		Err(EvalError::InvalidFunction),
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "abc".into(),
			args: vec![ ],
		}),
		Err(EvalError::InvalidFunction),
	);
	assert_eq!(
		eval_expression(&Expression::Function {
			name: "sub2".into(),
			args: vec![ ],
		}),
		Err(EvalError::InvalidFunction),
	);
}

#[test]
fn random_looping_tests() {
	// TODO: handle overflow stuff in this test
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
			eval_expression(&Expression::Function {
				name: "neg".into(),
				args: vec![ int_a.into() ]
			}),
			Ok((-int_a).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "neg".into(),
				args: vec![ float_a.into() ]
			}),
			Ok((-float_a).into())
		);

		// abs
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "abs".into(),
				args: vec![ int_a.into() ]
			}),
			Ok(int_a.abs().into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "abs".into(),
				args: vec![ float_a.into() ]
			}),
			Ok(float_a.abs().into())
		);

		// add
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "add".into(),
				args: vec![ ]
			}),
			Ok(0.into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "add".into(),
				args: vec![
					int_a.into(),
				]
			}),
			Ok(int_a.into())
		);
		if let Some(sum) = int_a.checked_add(int_b) {
			assert_eq!(
				eval_expression(&Expression::Function {
					name: "add".into(),
					args: vec![
						int_a.into(),
						int_b.into(),
					]
				}),
				Ok(sum.into())
			);
		}
		if let Some(sum) = int_b.checked_add(int_c) {
			assert_eq!(
				eval_expression(&Expression::Function {
					name: "add".into(),
					args: vec![
						int_b.into(),
						int_c.into(),
					]
				}),
				Ok(sum.into())
			);
		}
		if let Some(sum) = int_a
			.checked_add(int_b)
			.and_then(|s| s.checked_add(int_c))
			.and_then(|s| s.checked_add(int_d))
		{
			assert_eq!(
				eval_expression(&Expression::Function {
					name: "add".into(),
					args: vec![
						int_a.into(),
						int_b.into(),
						int_c.into(),
						int_d.into(),
					]
				}),
				Ok(sum.into())
			);
		}
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "add".into(),
				args: vec![
					float_a.into(),
				]
			}),
			Ok(float_a.into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "add".into(),
				args: vec![
					float_a.into(),
					float_b.into(),
				]
			}),
			Ok((float_a + float_b).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "add".into(),
				args: vec![
					float_b.into(),
					float_c.into(),
				]
			}),
			Ok((float_b + float_c).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "add".into(),
				args: vec![
					float_a.into(),
					float_b.into(),
					float_c.into(),
					float_d.into(),
				]
			}),
			Ok((float_a + float_b + float_c + float_d).into())
		);

		// sub
		if let Some(diff) = int_a.checked_sub(int_b) {
			assert_eq!(
				eval_expression(&Expression::Function {
					name: "sub".into(),
					args: vec![
						int_a.into(),
						int_b.into(),
					]
				}),
				Ok(diff.into())
			);
		}
		if let Some(diff) = int_b.checked_sub(int_c) {
			assert_eq!(
				eval_expression(&Expression::Function {
					name: "sub".into(),
					args: vec![
						int_b.into(),
						int_c.into(),
					]
				}),
				Ok(diff.into())
			);
		}
		if let Some(diff) = int_c.checked_sub(int_d) {
			assert_eq!(
				eval_expression(&Expression::Function {
					name: "sub".into(),
					args: vec![
						int_c.into(),
						int_d.into(),
					]
				}),
				Ok(diff.into())
			);
		}
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "sub".into(),
				args: vec![
					float_a.into(),
					float_b.into(),
				]
			}),
			Ok((float_a - float_b).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "sub".into(),
				args: vec![
					float_b.into(),
					float_c.into(),
				]
			}),
			Ok((float_b - float_c).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "sub".into(),
				args: vec![
					float_c.into(),
					float_d.into(),
				]
			}),
			Ok((float_c - float_d).into())
		);

		// mult
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "mult".into(),
				args: vec![ ]
			}),
			Ok(1.into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "mult".into(),
				args: vec![
					int_a.into(),
				]
			}),
			Ok(int_a.into())
		);
		if let Some(prod) = int_a.checked_mul(int_b) {
			assert_eq!(
				eval_expression(&Expression::Function {
					name: "mult".into(),
					args: vec![
						int_a.into(),
						int_b.into(),
					]
				}),
				Ok(prod.into())
			);
		}
		if let Some(prod) = int_b.checked_mul(int_c) {
			assert_eq!(
				eval_expression(&Expression::Function {
					name: "mult".into(),
					args: vec![
						int_b.into(),
						int_c.into(),
					]
				}),
				Ok(prod.into())
			);
		}
		if let Some(prod) = int_a
			.checked_mul(int_b)
			.and_then(|s| s.checked_mul(int_c))
			.and_then(|s| s.checked_mul(int_d))
		{
			assert_eq!(
				eval_expression(&Expression::Function {
					name: "mult".into(),
					args: vec![
						int_a.into(),
						int_b.into(),
						int_c.into(),
						int_d.into(),
					]
				}),
				Ok(prod.into())
			);
		}
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "mult".into(),
				args: vec![
					float_a.into(),
				]
			}),
			Ok(float_a.into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "mult".into(),
				args: vec![
					float_a.into(),
					float_b.into(),
				]
			}),
			Ok((float_a * float_b).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "mult".into(),
				args: vec![
					float_b.into(),
					float_c.into(),
				]
			}),
			Ok((float_b * float_c).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "mult".into(),
				args: vec![
					float_a.into(),
					float_b.into(),
					float_c.into(),
					float_d.into(),
				]
			}),
			Ok((float_a * float_b * float_c * float_d).into())
		);

		// div
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "div".into(),
				args: vec![
					int_a.into(),
					int_b.into(),
				]
			}),
			Ok((int_a / int_b).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "div".into(),
				args: vec![
					int_b.into(),
					int_c.into(),
				]
			}),
			Ok((int_b / int_c).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "div".into(),
				args: vec![
					int_c.into(),
					int_d.into(),
				]
			}),
			Ok((int_c / int_d).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "div".into(),
				args: vec![
					float_a.into(),
					float_b.into(),
				]
			}),
			Ok((float_a / float_b).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "div".into(),
				args: vec![
					float_b.into(),
					float_c.into(),
				]
			}),
			Ok((float_b / float_c).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "div".into(),
				args: vec![
					float_c.into(),
					float_d.into(),
				]
			}),
			Ok((float_c / float_d).into())
		);

		// remainder
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "remainder".into(),
				args: vec![
					int_a.into(),
					int_b.into(),
				]
			}),
			Ok((int_a % int_b).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "remainder".into(),
				args: vec![
					int_b.into(),
					int_c.into(),
				]
			}),
			Ok((int_b % int_c).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "remainder".into(),
				args: vec![
					int_c.into(),
					int_d.into(),
				]
			}),
			Ok((int_c % int_d).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "remainder".into(),
				args: vec![
					float_a.into(),
					float_b.into(),
				]
			}),
			Ok((float_a % float_b).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "remainder".into(),
				args: vec![
					float_b.into(),
					float_c.into(),
				]
			}),
			Ok((float_b % float_c).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "remainder".into(),
				args: vec![
					float_c.into(),
					float_d.into(),
				]
			}),
			Ok((float_c % float_d).into())
		);

		// exp
		// note that the exp of any number bigger than ~85 is "inf"
		// also note that inf != inf
		let int_a_small = int_a % 85;
		let float_a_small = float_a % 85.0;
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "exp".into(),
				args: vec![ int_a_small.into() ]
			}),
			Ok((int_a_small as f32).exp().into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "exp".into(),
				args: vec![ float_a_small.into() ]
			}),
			Ok(float_a_small.exp().into())
		);

		// exp2
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "exp2".into(),
				args: vec![ int_a_small.into() ]
			}),
			Ok((int_a_small as f32).exp2().into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "exp2".into(),
				args: vec![ float_a_small.into() ]
			}),
			Ok(float_a_small.exp2().into())
		);

		// pow
		if let Some(expected) = match u32::try_from(int_b) {
			Ok(u32_b) => int_a.checked_pow(u32_b).map(|x| Ok(Number::from(x))),
			Err(_) => None, // Don't try it at all if it can't be turned to u32
		} {
			assert_eq!(
				eval_expression(&Expression::Function {
					name: "pow".into(),
					args: vec![
						int_a.into(),
						int_b.into(),
					],
				}),
				expected,
				"Testing int pow with {} and {}",
				int_a,
				int_b,
			);
		}
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "pow".into(),
				args: vec![
					float_a.into(),
					int_b.into(),
				]
			}),
			Ok((float_a.powf(int_b as f32)).into()),
			"Testing mixed pow with {} and {}",
			float_a,
			int_b,
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "pow".into(),
				args: vec![
					float_a.into(),
					float_b.into(),
				]
			}),
			Ok(float_a.powf(float_b).into()),
			"Testing float pow with {} and {}",
			float_a,
			float_b,
		);

		// log
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "log".into(),
				args: vec![ int_a.into() ]
			}),
			if int_a <= 0 {
				Err(EvalError::Math)
			} else {
				Ok((int_a as f32).ln().into())
			}
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "log".into(),
				args: vec![ float_a.into() ]
			}),
			if float_a <= 0.0 {
				Err(EvalError::Math)
			} else {
				Ok(float_a.ln().into())
			}
		);

		// sqrt
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "sqrt".into(),
				args: vec![ int_a.into() ]
			}),
			if int_a <= 0 {
				Err(EvalError::Math)
			} else {
				Ok((int_a as f32).sqrt().into())
			}
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "sqrt".into(),
				args: vec![ float_a.into() ]
			}),
			if float_a <= 0.0 {
				Err(EvalError::Math)
			} else {
				Ok(float_a.sqrt().into())
			}
		);

		// hypot
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "hypot".into(),
				args: vec![ ]
			}),
			Ok(0.0.into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "hypot".into(),
				args: vec![
					int_a.into(),
				]
			}),
			Ok((int_a as f32).abs().into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "hypot".into(),
				args: vec![
					int_a.into(),
					int_b.into(),
				]
			}),
			Ok(((int_a as f32).hypot(int_b as f32)).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "hypot".into(),
				args: vec![
					int_b.into(),
					int_c.into(),
				]
			}),
			Ok(((int_b as f32).hypot(int_c as f32)).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "hypot".into(),
				args: vec![
					int_a.into(),
					int_b.into(),
					int_c.into(),
					int_d.into(),
				]
			}),
			Ok(((int_a as f32).hypot(int_b as f32).hypot(int_c as f32).hypot(int_d as f32)).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "hypot".into(),
				args: vec![
					float_a.into(),
				]
			}),
			Ok(float_a.into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "hypot".into(),
				args: vec![
					float_a.into(),
					float_b.into(),
				]
			}),
			Ok((float_a.hypot(float_b)).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "hypot".into(),
				args: vec![
					float_b.into(),
					float_c.into(),
				]
			}),
			Ok((float_b.hypot(float_c)).into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "hypot".into(),
				args: vec![
					float_a.into(),
					float_b.into(),
					float_c.into(),
					float_d.into(),
				]
			}),
			Ok(float_a.hypot(float_b).hypot(float_c).hypot(float_d).into())
		);

		// max
		let int_max = int_a.max(int_b).max(int_c).max(int_d);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "max".into(),
				args: vec![
					int_a.into(),
					int_b.into(),
					int_c.into(),
					int_d.into(),
				]
			}),
			Ok(int_max.into())
		);
		let float_max = float_a.max(float_b).max(float_c).max(float_d);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "max".into(),
				args: vec![
					float_a.into(),
					float_b.into(),
					float_c.into(),
					float_d.into(),
				]
			}),
			Ok(float_max.into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "max".into(),
				args: vec![
					int_a.into(),
					int_b.into(),
					int_c.into(),
					int_d.into(),
					float_a.into(),
					float_b.into(),
					float_c.into(),
					float_d.into(),
				]
			}),
			Ok(if (int_max as f32) > float_max {
				int_max.into()
			} else {
					float_max.into()
				})
		);

		// min
		let int_min = int_a.min(int_b).min(int_c).min(int_d);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "min".into(),
				args: vec![
					int_a.into(),
					int_b.into(),
					int_c.into(),
					int_d.into(),
				]
			}),
			Ok(int_min.into())
		);
		let float_min = float_a.min(float_b).min(float_c).min(float_d);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "min".into(),
				args: vec![
					float_a.into(),
					float_b.into(),
					float_c.into(),
					float_d.into(),
				]
			}),
			Ok(float_min.into())
		);
		assert_eq!(
			eval_expression(&Expression::Function {
				name: "min".into(),
				args: vec![
					int_a.into(),
					int_b.into(),
					int_c.into(),
					int_d.into(),
					float_a.into(),
					float_b.into(),
					float_c.into(),
					float_d.into(),
				]
			}),
			Ok(if (int_min as f32) < float_min {
				int_min.into()
			} else {
					float_min.into()
				})
		);

	}
}

#[test]
fn test_eval_string() {
	assert_eq!(
		eval_string("(add 1 2 3 4)"),
		Ok(10.into()),
	);
	assert_eq!(
		eval_string("(abs(mult 1.0 -3 5))"),
		Ok(15.0.into()),
	);
	assert_eq!(
		eval_string("(abs(mult 1.0 -3 5)"),
		Err(EvalError::ParseError(ParseError::Incomplete))
	);
}

#[test]
fn test_eval_let() {
	assert_eq!(
		eval_string("((let (x 0)) x)"),
		Ok(0.into()),
	);
	assert_eq!(
		eval_string("((let (x 10) (y x)) y)"),
		Ok(10.into()),
	);
	assert_eq!(
		eval_string("((let (x 10.0) (y 20)) (add x y))"),
		Ok(30.0.into()),
	);
}

#[test]
fn casting() {
	assert_eq!(
		eval_string("((let (float x 5)) x)"),
		Ok(5.0.into()),
	);
	assert_eq!(
		eval_string("((let (int x 10.5) (y x)) y)"),
		Ok(10.into()),
	);
	assert_eq!(
		eval_string("((let (int x 10.5) (float y x)) y)"),
		Ok(10.0.into()),
	);
}

#[test]
fn test_rand() {
	for _ in 0..=1000 {
		let Ok(num) = eval_string("(rand)") else {
			assert!(false, "Rand failed to return");
			unreachable!();
		};
		let Number::Float(f) = num else {
			assert!(false, "rand should return float");
			unreachable!();
		};
		assert!(f <= 1.0, "rand number should be less than 1");
		assert!(f >= 0.0, "rand number should be greather than 0");
	};
}

#[test]
fn test_print() {
	assert_eq!(eval_string("(print)"), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(print 10.0)"), Ok(10.0.into()));
	assert_eq!(eval_string("(print (mult 5 2 3))"), Ok(30.into()));
	assert_eq!(eval_string("(print 1 2)"), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(print 1 2 3)"), Err(EvalError::ArgCount));
}

#[test]
fn test_equal() {
	assert_eq!(eval_string("(equal)"), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(equal 0)"), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(equal 0 0)"), Ok(1.into()));
	assert_eq!(eval_string("(equal 0 1)"), Ok(0.into()));
	assert_eq!(eval_string("(equal 1 0)"), Ok(0.into()));
	assert_eq!(eval_string("(less 1.1 1)"), Ok(0.into()));
	assert_eq!(eval_string("(equal 0 1 2)"), Err(EvalError::ArgCount));
}

#[test]
fn test_less() {
	assert_eq!(eval_string("(less)"), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(less 0)"), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(less 0 0)"), Ok(0.into()));
	assert_eq!(eval_string("(less 0 1)"), Ok(1.into()));
	assert_eq!(eval_string("(less 1 0)"), Ok(0.into()));
	assert_eq!(eval_string("(less 1.1 1)"), Ok(0.into()));
	assert_eq!(eval_string("(less 0 1 2)"), Err(EvalError::ArgCount));
}

#[test]
fn test_greater() {
	assert_eq!(eval_string("(greater)"), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(greater 0)"), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(greater 0 0)"), Ok(0.into()));
	assert_eq!(eval_string("(greater 0 1)"), Ok(0.into()));
	assert_eq!(eval_string("(greater 1 0)"), Ok(1.into()));
	assert_eq!(eval_string("(greater 1.1 1)"), Ok(1.into()));
	assert_eq!(eval_string("(greater 0 1 2)"), Err(EvalError::ArgCount));
}

#[test]
fn test_cond() {
	assert_eq!(eval_string("(cond)"), Err(EvalError::ParseError(ParseError::Invalid)));
	assert_eq!(eval_string("(cond 0)"), Err(EvalError::ParseError(ParseError::Invalid)));
	assert_eq!(eval_string("(cond 0 1)"), Err(EvalError::ParseError(ParseError::Invalid)));
	assert_eq!(eval_string("(cond 0 1 2)"), Ok(2.into()));
	assert_eq!(eval_string("(cond 1 1 2)"), Ok(1.into()));
	assert_eq!(eval_string("(cond 0 1 2 3)"), Err(EvalError::ParseError(ParseError::Invalid)));
	assert_eq!(eval_string("(cond 0.0 1 2)"), Ok(2.into()));
	assert_eq!(eval_string("(cond 0.5 1 2)"), Ok(1.into()));
}

#[test]
fn test_lambda() {
	assert_eq!(eval_string("((let (f lambda () 0)) (f))"), Ok(0.into()));
	assert_eq!(eval_string("((let (f lambda (x y) (add x y))) (f 10 5))"), Ok(15.into()));
	//factorial
	assert_eq!(eval_string("((let (f lambda (x) (cond (equal x 0) 1 (mult x (f (sub x 1)) ) ) )) (f 5))"), Ok(120.into()));
	assert_eq!(eval_string("((let (int f lambda (x) (cond (less x 0) quit (cond (equal x 0) 1 (mult x (f (sub x 1)) ) ) ) )) (f 5))"), Ok(120.into()));
	assert_eq!(eval_string("((let (int f lambda (x) (cond (less x 0) quit (cond (equal x 0) 1 (mult x (f (sub x 1)) ) ) ) )) (f 10))"), Ok(3628800.into()));
	assert_eq!(eval_string("((let (int f lambda (x) (cond (less x 0) quit (cond (equal x 0) 1 (mult x (f (sub x 1)) ) ) ) )) (f 10.0))"), Ok(3628800.into()));
	assert_eq!(eval_string("((let (int f lambda (x) (cond (less x 0) quit (cond (equal x 0) 1 (mult x (f (sub x 1)) ) ) ) )) (f -5))"), Err(EvalError::UserQuit));
	assert_eq!(eval_string("((let (int f lambda (x) (cond (less x 0) quit (cond (equal x 0) 1 (mult x (f (sub x 1)) ) ) ) ))"), Err(EvalError::ParseError(ParseError::Incomplete)));
	assert_eq!(eval_string("((let (int f lambda (x) (cond (less x 0) quit (cond (equal x 0) 1 (mult x (f (sub x 1)) ) ) ) )) (f))"), Err(EvalError::ArgCount));
	assert_eq!(eval_string("((let (int f lambda (x) (cond (less x 0) quit (cond (equal x 0) 1 (mult x (f (sub x 1)) ) ) ) )) (f 5 1))"), Err(EvalError::ArgCount));
}
