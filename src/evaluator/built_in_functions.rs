use super::*;
use std::io::{self, Write};

pub type BuiltinFunction<'exprs, 'src> = dyn Fn(&'exprs [Expression<'src>], Rc<RefCell<Environment<'src>>>) -> ExpressionResult<'src>;

pub fn get_builtin_function<'a>(name: &str) -> Option<&BuiltinFunction<'_, 'a>> {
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
		"read" => Some(&eval_read),
		"rand" => Some(&eval_rand),
		"equal" => Some(&eval_equal),
		"less" => Some(&eval_less),
		"greater" => Some(&eval_greater),
		"print" => Some(&eval_print),
		_ => None
	}
}

fn eval_neg<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	match args[..] {
		[ ref expr ] => Ok(-expr.eval(env)?),
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_abs<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	match args[..] {
		[ ref expr ] => Ok(expr.eval(env)?.abs()),
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_add<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	let mut res = 0.into();
	for arg in args {
		res += arg.eval(Rc::clone(&env))?;
	}
	Ok(res)
}

fn eval_sub<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	match args[..] {
		[ ref expr1, ref expr2 ] => Ok(expr1.eval(Rc::clone(&env))? - expr2.eval(env)?),
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_mult<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	let mut res = 1.into();
	for arg in args {
		res *= arg.eval(Rc::clone(&env))?;
	}
	Ok(res)
}

fn eval_div<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	match args[..] {
		[ ref expr1, ref expr2 ] => {
			let num2 = expr2.eval(Rc::clone(&env))?;
			if let Number::Int(0) = num2 {
				Err(EvalError::Math)
			} else {
				Ok(expr1.eval(env)? / num2)
			}
		},
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_remainder<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	match args[..] {
		[ ref expr1, ref expr2 ] => {
			let num2 = expr2.eval(Rc::clone(&env))?;
			if let Number::Int(0) = num2 {
				Err(EvalError::Math)
			} else {
				Ok(expr1.eval(env)? % num2)
			}
		},
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_exp<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	match args[..] {
		[ ref expr ] => Ok(expr.eval(env)?.exp()),
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_exp2<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	match args[..] {
		[ ref expr ] => Ok(expr.eval(env)?.exp2()),
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_pow<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	match args[..] {
		[ ref expr1, ref expr2 ] => match (expr1.eval(Rc::clone(&env))?, expr2.eval(env)?){
			(Number::Int(_)                 , Number::Int(..0)) => Err(EvalError::Math),
			(Number::Int(self_inner)   , Number::Int(other_inner)) => Ok(self_inner.pow(other_inner as u32).into()),
			(Number::Int(self_inner)   , Number::Float(other_inner)) => Ok((self_inner as f32).powf(other_inner).into()),
			(Number::Float(self_inner) , Number::Int(other_inner))   => Ok(self_inner.powf(other_inner as f32).into()),
			(Number::Float(self_inner) , Number::Float(other_inner)) => Ok(self_inner.powf(other_inner).into()),
		},
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_log<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	match args[..] {
		[ ref expr ] => match expr.eval(env)? {
			Number::Float(..=0.0) |
			Number::Int(..=0) => Err(EvalError::Math),
			num => Ok(num.log()),
		},
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_sqrt<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	match args[..] {
		[ ref expr ] => match expr.eval(env)? {
			Number::Float(..0.0) |
			Number::Int(..0) => Err(EvalError::Math),
			num => Ok(num.sqrt()),
		}
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_cbrt<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	match args[..] {
		[ ref expr ] => Ok(expr.eval(env)?.cbrt()),
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_hypot<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	let mut res = Number::from(0.0);
	for arg in args {
		res = res.hypot(arg.eval(Rc::clone(&env))?);
	}
	Ok(res)
}

fn eval_max<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	let Some(first) = args.first() else {
		return Err(EvalError::ArgCount);
	};
	let mut res = first.eval(Rc::clone(&env))?;
	for arg in args {
		let num = arg.eval(Rc::clone(&env))?;
		if res.to_float() < num.to_float() {
			res = num;
		}
	}
	Ok(res)
}

fn eval_min<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	let Some(first) = args.first() else {
		return Err(EvalError::ArgCount);
	};
	let mut res = first.eval(Rc::clone(&env))?;
	for arg in args {
		let num = arg.eval(Rc::clone(&env))?;
		if res.to_float() > num.to_float() {
			res = num;
		}
	}
	Ok(res)
}

fn eval_read<'a>(args: &[Expression<'a>], _env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	let [] = args[..] else {
		return Err(EvalError::ArgCount);
	};
	print!("read :: ");
	io::stdout().flush().map_err(|_| EvalError::IO)?;
	let mut buffer = String::new();
	std::io::stdin().read_line(&mut buffer).map_err(|_| EvalError::IO)?;
	if let Ok(i) = buffer.trim_end().parse::<i64>() {
		Ok(i.into())
	} else if let  Ok(f) = buffer.trim_end().parse::<f32>() {
		Ok(f.into())
	} else {
		Err(EvalError::IO)
	}
}

fn eval_rand<'a>(args: &[Expression<'a>], _env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	let [] = args[..] else {
		return Err(EvalError::ArgCount);
	};
	Ok(rand::random::<f32>().into())
}

fn eval_equal<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	match args[..] {
		[ ref expr1, ref expr2 ] => Ok(if expr1.eval(Rc::clone(&env))?.to_float() == expr2.eval(env)?.to_float() {
			1
		} else {
			0
		}.into()),
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_less<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	match args[..] {
		[ ref expr1, ref expr2 ] => Ok(if expr1.eval(Rc::clone(&env))?.to_float() < expr2.eval(env)?.to_float() {
			1
		} else {
			0
		}.into()),
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_greater<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	match args[..] {
		[ ref expr1, ref expr2 ] => Ok(if expr1.eval(Rc::clone(&env))?.to_float() > expr2.eval(env)?.to_float() {
			1 
		} else {
			0
		}.into()),
		_ => Err(EvalError::ArgCount),
	}
}

fn eval_print<'a>(args: &[Expression<'a>], env: Rc<RefCell<Environment<'a>>>) -> ExpressionResult<'a> {
	let res = match args[..] {
		[ ref expr ] => Ok(expr.eval(env)?),
		_ => Err(EvalError::ArgCount),
	}?;
	println!("{:?}", res);
	Ok(res)
}
