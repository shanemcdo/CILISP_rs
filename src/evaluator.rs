mod built_in_functions;
mod number_methods;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod john_tests;

use built_in_functions::get_builtin_function;
use super::parser::{Expression, Number, ParseError, parse_string};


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
	pub fn eval(&self) -> ExpressionResult {
		match &self {
			Expression::Number(num) => Ok(*num),
			Expression::Function { name, args } => {
				if let Some(function) = get_builtin_function(name.as_str()) {
					return function(args);
				};
				Err(EvalError::InvalidFunction)
			},
			Expression::Let { .. } => todo!(),
			Expression::Symbol(name) => Err(EvalError::UnknownVariable),
			Expression::Quit => Err(EvalError::UserQuit),
		}
	}
}

pub fn eval_expression(expr: Expression) -> ExpressionResult {
	expr.eval()
}

pub fn eval_string(string: String) -> ExpressionResult {
	parse_string(string).map_err(EvalError::ParseError)?.eval()
}
