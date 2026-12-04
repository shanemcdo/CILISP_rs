use crate::evaluator::EvalError::ArgCount;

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
		"cbrt" => Some(&eval_cbrt),
		"hypot" => Some(&eval_hypot),
		"max" => Some(&eval_max),
		"min" => Some(&eval_min),
		_ => None
	}
}

fn eval_neg(args: &[Expression]) -> ExpressionResult { 
	match args[..] {
		[ ref expr ] => Ok(-expr.eval()?),
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_abs(args: &[Expression]) -> ExpressionResult { 
	match args[..] {
		[ ref expr ] => Ok(expr.eval()?.abs()),
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_add(args: &[Expression]) -> ExpressionResult { 
	let mut res = 0.into();
	for arg in args {
		res += arg.eval()?;
	}
	Ok(res)
}

fn eval_sub(args: &[Expression]) -> ExpressionResult {
	match args[..] {
		[ ref expr1, ref expr2 ] => Ok(expr1.eval()? - expr2.eval()?),
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_mult(args: &[Expression]) -> ExpressionResult { 
	let mut res = 1.into();
	for arg in args {
		res *= arg.eval()?;
	}
	Ok(res)
}

fn eval_div(args: &[Expression]) -> ExpressionResult { 
	match args[..] {
		[ ref expr1, ref expr2 ] => {
			let num2 = expr2.eval()?;
			if let Number::Int(0) = num2 {
				Err(EvalError::Math)
			} else {
				Ok(expr1.eval()? / num2)
			}
		},
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_remainder(args: &[Expression]) -> ExpressionResult { 
	match args[..] {
		[ ref expr1, ref expr2 ] => {
			let num2 = expr2.eval()?;
			if let Number::Int(0) = num2 {
				Err(EvalError::Math)
			} else {
				Ok(expr1.eval()? % num2)
			}
		},
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_exp(args: &[Expression]) -> ExpressionResult { 
	match args[..] {
		[ ref expr ] => Ok(expr.eval()?.exp()),
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_exp2(args: &[Expression]) -> ExpressionResult { 
	match args[..] {
		[ ref expr ] => Ok(expr.eval()?.exp2()),
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_pow(args: &[Expression]) -> ExpressionResult { 
	match args[..] {
		[ ref expr1, ref expr2 ] => match (expr1.eval()?, expr2.eval()?){
			(Number::Int(_)                 , Number::Int(..=0)) => Err(EvalError::Math),
			(Number::Int(self_inner)   , Number::Int(other_inner)) => Ok(self_inner.pow(other_inner as u32).into()),
			(Number::Int(self_inner)   , Number::Float(other_inner)) => Ok((self_inner as f32).powf(other_inner).into()),
			(Number::Float(self_inner) , Number::Int(other_inner))   => Ok(self_inner.powf(other_inner as f32).into()),
			(Number::Float(self_inner) , Number::Float(other_inner)) => Ok(self_inner.powf(other_inner).into()),
		},
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_log(args: &[Expression]) -> ExpressionResult { 
	match args[..] {
		[ ref expr ] => match expr.eval()? {
			Number::Float(..=0.0) |
			Number::Int(..=0) => Err(EvalError::Math),
			num => Ok(num.log()),
		},
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_sqrt(args: &[Expression]) -> ExpressionResult { 
	match args[..] {
		[ ref expr ] => match expr.eval()? {
			Number::Float(..0.0) |
			Number::Int(..0) => Err(EvalError::Math),
			num => Ok(num.sqrt()),
		}
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_cbrt(args: &[Expression]) -> ExpressionResult { 
	match args[..] {
		[ ref expr ] => match expr.eval()? {
			Number::Float(..0.0) |
			Number::Int(..0) => Err(EvalError::Math),
			num => Ok(num.cbrt()),
		}
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_hypot(args: &[Expression]) -> ExpressionResult { 
	let mut res = Number::from(0.0);
	for arg in args {
		res = res.hypot(arg.eval()?);
	}
	Ok(res)
}

fn eval_max(args: &[Expression]) -> ExpressionResult { 
	let Some(first) = args.first() else { 
		return Err(EvalError::ArgCount);
	};
	let mut res = first.eval()?;
	for arg in args {
		let num = arg.eval()?;
		if res.to_float() < num.to_float() {
			res = num;
		}
	}
	Ok(res)
}

fn eval_min(args: &[Expression]) -> ExpressionResult { 
	let Some(first) = args.first() else { 
		return Err(EvalError::ArgCount);
	};
	let mut res = first.eval()?;
	for arg in args {
		let num = arg.eval()?;
		if res.to_float() > num.to_float() {
			res = num;
		}
	}
	Ok(res)
}
