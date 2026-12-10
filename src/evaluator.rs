mod built_in_functions;
mod number_methods;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod john_tests;

use built_in_functions::get_builtin_function;
use super::parser::{Expression, Number, ParseError, parse_string};
use super::tokenizer::Type;
use std::collections::HashMap;
use std::rc::Rc;
use std::cell::RefCell;

struct Environment {
	parent: Option<Rc<RefCell<Environment>>>,
	symbols: HashMap<String, Number>,
}

impl Environment {
	fn new() -> Rc<RefCell<Self>> {
		Rc::new(RefCell::new(Self {
			parent: None,
			symbols: HashMap::new(),
		}))
	}
}

#[derive(PartialEq, Debug)]
pub enum EvalError {
	ArgCount,
	InvalidFunction,
	Math,
	UserQuit,
	UnknownVariable,
	ParseError(ParseError)
}

// TODO: maybe consider including warnings somehow? maybe in EvalError?
pub type ExpressionResult = Result<Number, EvalError>;

impl Expression {
	fn eval(&self, env: Rc<RefCell<Environment>>) -> ExpressionResult {
		match &self {
			Expression::Number(num) => Ok(*num),
			Expression::Function { name, args } => {
				if let Some(function) = get_builtin_function(name.as_str()) {
					return function(args, env);
				};
				Err(EvalError::InvalidFunction)
			},
			Expression::Let { symbols, expr } => {
				let new_env = Environment::new();
				new_env.borrow_mut().parent = Some(Rc::clone(&env));
				for (typ, symbol, expr) in symbols {
					let mut num = expr.eval(Rc::clone(&new_env))?;
					if let Some(typ) = typ {
						num = match typ {
							Type::Int => num.to_int(),
							Type::Float => Ok(num.to_float().into()),
						}?;
					}
					new_env.borrow_mut().symbols.insert(
						symbol.clone(),
						num
					);
				};
				expr.eval(new_env)
			},
			Expression::Cond { condition, true_expr, false_expr } => {
				if condition.eval(Rc::clone(&env))?.to_float() != 0.0 {
					true_expr.eval(env)
				} else {
					false_expr.eval(env)
				}
			},
			Expression::Symbol(name) => {
				let mut current_env = Some(env);
				while let Some(env) = current_env {
					if let Some(num) = env.borrow().symbols.get(name) {
						return Ok(*num);
					};
					current_env = env.borrow().parent.clone();
				};
				Err(EvalError::UnknownVariable)
			},
			Expression::Quit => Err(EvalError::UserQuit),
		}
	}
}

pub fn eval_expression(expr: Expression) -> ExpressionResult {
	expr.eval(Environment::new())
}

pub fn eval_string(string: String) -> ExpressionResult {
	eval_expression(parse_string(string).map_err(EvalError::ParseError)?)
}
