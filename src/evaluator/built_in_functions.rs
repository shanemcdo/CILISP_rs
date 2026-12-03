use super::{ExpressionResult, Expression, EvalError, Number};

pub fn get_builtin_function(name: &str) -> Option<&dyn Fn(&[Expression]) -> ExpressionResult> {
	match name {
		"neg" => Some(&eval_neg),
		"abs" => Some(&eval_abs),
		"add" => Some(&eval_add),
		"sub" => Some(&eval_sub),
		"mult" => Some(&eval_mult),
		"div" => Some(&eval_div),
		"remainder" => Some(&eval_remainder),
		"exp" => Some(&eval_exp),
		"exp2" => Some(&eval_exp2),
		"pow" => Some(&eval_pow),
		"log" => Some(&eval_log),
		"sqrt" => Some(&eval_sqrt),
		"hypot" => Some(&eval_hypot),
		"max" => Some(&eval_max),
		"min" => Some(&eval_min),
		_ => None
	}
}

fn eval_neg(args: &[Expression]) -> ExpressionResult { 
	let [ ref expr ] = args[..] else {
		return Err(EvalError::ArgCount);
	};
	let number = expr.eval()?;
	Ok(match number {
		Number::Int(i) => (-i).into(),
		Number::Float(f) => (-f).into(),
	})
}

fn eval_abs(args: &[Expression]) -> ExpressionResult { unimplemented!() }

fn eval_add(args: &[Expression]) -> ExpressionResult { unimplemented!() }

fn eval_sub(args: &[Expression]) -> ExpressionResult { unimplemented!() }

fn eval_mult(args: &[Expression]) -> ExpressionResult { unimplemented!() }

fn eval_div(args: &[Expression]) -> ExpressionResult { unimplemented!() }

fn eval_remainder(args: &[Expression]) -> ExpressionResult { unimplemented!() }

fn eval_exp(args: &[Expression]) -> ExpressionResult { unimplemented!() }

fn eval_exp2(args: &[Expression]) -> ExpressionResult { unimplemented!() }

fn eval_pow(args: &[Expression]) -> ExpressionResult { unimplemented!() }

fn eval_log(args: &[Expression]) -> ExpressionResult { unimplemented!() }

fn eval_sqrt(args: &[Expression]) -> ExpressionResult { unimplemented!() }

fn eval_hypot(args: &[Expression]) -> ExpressionResult { unimplemented!() }

fn eval_max(args: &[Expression]) -> ExpressionResult { unimplemented!() }

fn eval_min(args: &[Expression]) -> ExpressionResult { unimplemented!() }
