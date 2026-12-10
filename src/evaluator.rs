mod built_in_functions;
mod number_methods;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod john_tests;

use built_in_functions::get_builtin_function;
use super::parser::{Expression, Number, ParseError, Definition, parse_string};
use super::tokenizer::Type;
use std::collections::HashMap;
use std::rc::Rc;
use std::cell::RefCell;

#[derive(Debug)]
struct Environment {
	parent: Option<Rc<RefCell<Environment>>>,
	symbols: HashMap<String, Number>,
	lambdas: HashMap<String, Lambda>,
}

impl Environment {
	fn new() -> Rc<RefCell<Self>> {
		Rc::new(RefCell::new(Self {
			parent: None,
			symbols: HashMap::new(),
			lambdas: HashMap::new(),
		}))
	}
}

#[derive(Debug)]
struct Lambda {
	casting_type: Option<Type>,
	args: Vec<String>,
	expr: Expression,
}

#[derive(PartialEq, Debug)]
pub enum EvalError {
	ArgCount,
	InvalidFunction,
	Math,
	UserQuit,
	UnknownVariable,
	IO,
	#[allow(dead_code)]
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
				let mut current_env = Some(env.clone());
				while let Some(curr_env) = current_env {
					if let Some(lambda) = curr_env.borrow().lambdas.get(name) {
						let new_env = Environment::new();
						new_env.borrow_mut().parent = Some(Rc::clone(&env));
						if lambda.args.len() != args.len() {
							return Err(EvalError::ArgCount);
						}
						for (symbol, arg) in lambda.args.iter().zip(args) {
							let num = arg.eval(Rc::clone(&env))?;
							new_env.borrow_mut().symbols.insert(symbol.to_string(), num);
						}
						let mut num = lambda.expr.eval(new_env)?;
						if let Some(typ) = lambda.casting_type {
							num = num.cast(typ);
						};
						return Ok(num);
					};
					current_env = curr_env.borrow().parent.clone();
				};
				Err(EvalError::InvalidFunction)
			},
			Expression::Let { symbols, expr } => {
				// TODO: figure out how to do this with less cloning
				let new_env = Environment::new();
				new_env.borrow_mut().parent = Some(Rc::clone(&env));
				for (typ, symbol, def) in symbols {
					match def {
						Definition::Expression(expr) => {
							let mut num = expr.eval(Rc::clone(&new_env))?;
							if let Some(typ) = typ {
								num = num.cast(*typ);
							}
							new_env.borrow_mut().symbols.insert(
								symbol.clone(),
								num
							);
						},
						Definition::Lambda { args, expr } => {
							new_env.borrow_mut().lambdas.insert(symbol.clone(), Lambda {
								casting_type: *typ,
								args: args.clone(),
								expr: expr.clone(),
							});
						}
					}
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

pub fn eval_expression(expr: &Expression) -> ExpressionResult {
	expr.eval(Environment::new())
}

#[allow(dead_code)]
pub fn eval_string(string: &str) -> ExpressionResult {
	eval_expression(&parse_string(string).map_err(EvalError::ParseError)?)
}
