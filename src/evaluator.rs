mod built_in_functions;
mod number_methods;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod john_tests;

use built_in_functions::get_builtin_function;
use super::parser::{Expression, Number, ParseError, parse_string};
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
				for (symbol, expr) in symbols {
					new_env.borrow_mut().symbols.insert(
						symbol.clone(),
						expr.eval(Rc::clone(&new_env))?
					);
				};
				expr.eval(new_env)
			},
			Expression::Symbol(name) => match env.borrow().symbols.get(name) {
				Some(num) => Ok(*num),
				None => Err(EvalError::UnknownVariable),
			}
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
