use super::{ExpressionResult, Expression, EvalError};

pub fn get_builtin_function(name: &str) -> Option<&dyn Fn(&Vec<Expression>) -> ExpressionResult> {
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

fn eval_neg(args: &Vec<Expression>) -> ExpressionResult { unimplemented!() }
fn eval_abs(args: &Vec<Expression>) -> ExpressionResult { unimplemented!() }
fn eval_add(args: &Vec<Expression>) -> ExpressionResult { unimplemented!() }
fn eval_sub(args: &Vec<Expression>) -> ExpressionResult { unimplemented!() }
fn eval_mult(args: &Vec<Expression>) -> ExpressionResult { unimplemented!() }
fn eval_div(args: &Vec<Expression>) -> ExpressionResult { unimplemented!() }
fn eval_remainder(args: &Vec<Expression>) -> ExpressionResult { unimplemented!() }
fn eval_exp(args: &Vec<Expression>) -> ExpressionResult { unimplemented!() }
fn eval_exp2(args: &Vec<Expression>) -> ExpressionResult { unimplemented!() }
fn eval_pow(args: &Vec<Expression>) -> ExpressionResult { unimplemented!() }
fn eval_log(args: &Vec<Expression>) -> ExpressionResult { unimplemented!() }
fn eval_sqrt(args: &Vec<Expression>) -> ExpressionResult { unimplemented!() }
fn eval_hypot(args: &Vec<Expression>) -> ExpressionResult { unimplemented!() }
fn eval_max(args: &Vec<Expression>) -> ExpressionResult { unimplemented!() }
fn eval_min(args: &Vec<Expression>) -> ExpressionResult { unimplemented!() }
