use super::*;
use crate::tokenizer::TokenizerError;

// https://github.com/dempseyucla/232_CILISP/blob/master/instructions/task_1.md#cleaning_up
#[test]
fn task1() {
	// number
	assert_eq!(eval_string("0".into()), Ok(0.into()));
	assert_eq!(eval_string("0.".into()), Ok(0.0.into()));
	assert_eq!(eval_string("1".into()), Ok(1.into()));
	assert_eq!(eval_string("1.".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("0.0".into()), Ok(0.000000.into()));
	assert_eq!(eval_string("0.5".into()), Ok(0.500000.into()));
	assert_eq!(eval_string("+0".into()), Ok(0.into()));
	assert_eq!(eval_string("+10.55".into()), Ok(10.550000.into()));
	assert_eq!(eval_string("-12.87".into()), Ok((-12.870000).into()));
	assert_eq!(eval_string("-12.".into()), Ok((-12.000000).into()));
	assert_eq!(eval_string("-12".into()), Ok((-12).into()));
	assert_eq!(eval_string(".34 ".into()), Err(EvalError::ParseError(ParseError::TokenizerError(TokenizerError::UnexpectedChar('.')))));

	// neg
	assert_eq!(eval_string("(neg 5)".into()), Ok((-5).into()));
	assert_eq!(eval_string("(neg 5.5)".into()), Ok((-5.500000).into()));
	assert_eq!(eval_string("(neg -5.0)".into()), Ok(5.000000.into()));
	assert_eq!(eval_string("(neg -5)".into()), Ok(5.into()));
	assert_eq!(eval_string("(neg)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(neg 1 2)".into()), Err(EvalError::ArgCount)); // differs from john testing

	// abs
	assert_eq!(eval_string("(abs 1)".into()), Ok(1.into()));
	assert_eq!(eval_string("(abs 1.2)".into()), Ok(1.200000.into()));
	assert_eq!(eval_string("(abs -3)".into()), Ok(3.into()));
	assert_eq!(eval_string("(abs 0)".into()), Ok(0.into()));
	assert_eq!(eval_string("(abs 0.0)".into()), Ok(0.000000.into()));
	assert_eq!(eval_string("(abs -1.4)".into()), Ok(1.400000.into()));
	assert_eq!(eval_string("(abs)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(abs -1 2)".into()), Err(EvalError::ArgCount));

	// add
	assert_eq!(eval_string("(add)".into()), Ok(0.into()));
	assert_eq!(eval_string("(add 1)".into()), Ok(1.into()));
	assert_eq!(eval_string("(add 1.0)".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(add 1 2 3 4 5)".into()), Ok(15.into()));
	assert_eq!(eval_string("(add 1 -2 3 -4 5 -6)".into()), Ok((-3).into()));
	assert_eq!(eval_string("(add 0.0 1 -2 3 -4 5 -6)".into()), Ok((-3.000000).into()));
	assert_eq!(eval_string("(add 1 -1.0)".into()), Ok(0.000000.into()));

	// sub
	assert_eq!(eval_string("(sub)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(sub 1)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(sub 1.0)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(sub 1 2)".into()), Ok((-1).into()));
	assert_eq!(eval_string("(sub 2 1)".into()), Ok(1.into()));
	assert_eq!(eval_string("(sub 2 -1)".into()), Ok(3.into()));
	assert_eq!(eval_string("(sub 2.0 1)".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(sub 2.0 -1)".into()), Ok(3.000000.into()));
	assert_eq!(eval_string("(sub 1 1.0)".into()), Ok(0.000000.into()));
	assert_eq!(eval_string("(sub 2.0 1.0)".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(sub 1 2 3)".into()), Err(EvalError::ArgCount));

	// mult
	assert_eq!(eval_string("(mult)".into()), Ok(1.into()));
	assert_eq!(eval_string("(mult 1)".into()), Ok(1.into()));
	assert_eq!(eval_string("(mult 1.0)".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(mult -1)".into()), Ok((-1).into()));
	assert_eq!(eval_string("(mult -1 -1.0)".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(mult 1 -2 3 -4 5)".into()), Ok(120.into()));
	assert_eq!(eval_string("(mult -1.0 2 -3.0 4 -5)".into()), Ok((-120.000000).into()));

	// div
	assert_eq!(eval_string("(div)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(div 1)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(div 1.0)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(div 1 2)".into()), Ok(0.into()));
	assert_eq!(eval_string("(div 1.0 2)".into()), Ok(0.500000.into()));
	assert_eq!(eval_string("(div 2 1)".into()), Ok(2.into()));
	assert_eq!(eval_string("(div 2.0 1)".into()), Ok(2.000000.into()));
	assert_eq!(eval_string("(div 5 2.0)".into()), Ok(2.500000.into()));
	assert_eq!(eval_string("(div -20.0 4)".into()), Ok((-5.000000).into()));
	assert_eq!(eval_string("(div 1 2 3 4)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(div 1 2 3)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(div 5.0 2 3)".into()), Err(EvalError::ArgCount));

	// remainder
	// I'm going to comment out negative remainder testing because
	// rust and c remainder behavior seem to differ for negatives
	assert_eq!(eval_string("(remainder)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(remainder 1)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(remainder 0)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(remainder -1.0)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(remainder 1 2)".into()), Ok(1.into()));
	assert_eq!(eval_string("(remainder 2 1)".into()), Ok(0.into()));
	assert_eq!(eval_string("(remainder 2.5 1)".into()), Ok(0.500000.into()));
	assert_eq!(eval_string("(remainder 2 3)".into()), Ok(2.into()));
	// assert_eq!(eval_string("(remainder -6 10)".into()), Ok(4.into()));
	// assert_eq!(eval_string("(remainder -6.0 10.0)".into()), Ok(4.000000.into()));
	// assert_eq!(eval_string("(remainder -6.0 -10.0)".into()), Ok(4.000000.into()));
	assert_eq!(eval_string("(remainder 1 2 3)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(remainder 23 7 10)".into()), Err(EvalError::ArgCount));

	// exp
	assert_eq!(eval_string("(exp)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(exp 1)".into()), Ok(2.718282.into()));
	assert_eq!(eval_string("(exp -1)".into()), Ok(0.367879.into()));
	assert_eq!(eval_string("(exp 5.0)".into()), Ok(148.413159.into()));
	assert_eq!(eval_string("(exp -2.0)".into()), Ok(0.135335.into()));
	assert_eq!(eval_string("(exp 1 2)".into()), Err(EvalError::ArgCount));

	// exp2
	assert_eq!(eval_string("(exp2)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(exp2 1)".into()), Ok(2.0.into())); // John explicitly states that return type is alwaus double but has return listed as int for this
	assert_eq!(eval_string("(exp2 1.0)".into()), Ok(2.000000.into()));
	assert_eq!(eval_string("(exp2 0)".into()), Ok(1.0.into())); // John explicitly states that return type is alwaus double but has return listed as int for this
	assert_eq!(eval_string("(exp2 0.0)".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(exp2 0.5)".into()), Ok(1.414214.into()));
	assert_eq!(eval_string("(exp2 -2)".into()), Ok(0.250000.into()));
	assert_eq!(eval_string("(exp2 20.0)".into()), Ok(1048576.000000.into()));
	assert_eq!(eval_string("(exp2 1 2)".into()), Err(EvalError::ArgCount));

	// pow
	assert_eq!(eval_string("(pow)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(pow 1)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(pow 1.0)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(pow 1 1)".into()), Ok(1.into()));
	assert_eq!(eval_string("(pow 1 1.0)".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(pow 2 1)".into()), Ok(2.into()));
	assert_eq!(eval_string("(pow 2.1 1)".into()), Ok(2.100000.into()));
	// TODO: fix this
	// assert_eq!(eval_string("(pow -2 0.5)".into()), Ok(nan.into()));
	assert_eq!(eval_string("(pow -2 0)".into()), Ok(1.into()));
	assert_eq!(eval_string("(pow -2.0 0.0)".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(pow -2.0 0)".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(pow 3 3)".into()), Ok(27.into()));
	assert_eq!(eval_string("(pow 3.0 3)".into()), Ok(27.000000.into()));
	assert_eq!(eval_string("(pow 27 (div 1 3.0))".into()), Ok(3.000000.into()));
	assert_eq!(eval_string("(pow 1 2 3)".into()), Err(EvalError::ArgCount));

	// log
	assert_eq!(eval_string("(log)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(log 1)".into()), Ok(0.000000.into()));
	// TODO: fix this
	// pretty sure these will have to differ
	// assert_eq!(eval_string("(log 0)".into()), Ok(-inf.into()));
	// assert_eq!(eval_string("(log -1)".into()), Ok(nan.into()));
	// assert_eq!(eval_string("(log 0.0)".into()), Ok(-inf.into()));
	// assert_eq!(eval_string("(log -1.0)".into()), Ok(nan.into()));
	assert_eq!(eval_string("(log (exp 1))".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(div (log 27) (log 3))".into()), Ok(3.000000.into()));
	assert_eq!(eval_string("(div (log 27.0) (log 3))".into()), Ok(3.000000.into()));
	assert_eq!(eval_string("(log 1 2)".into()), Err(EvalError::ArgCount));

	// sqrt
	assert_eq!(eval_string("(sqrt)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(sqrt 1)".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(sqrt 1.0)".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(sqrt 0)".into()), Ok(0.000000.into()));
	assert_eq!(eval_string("(sqrt 0.0)".into()), Ok(0.000000.into()));
	assert_eq!(eval_string("(sqrt -1)".into()), Err(EvalError::Math)); // differs from john testing
	assert_eq!(eval_string("(sqrt -1.0)".into()), Err(EvalError::Math)); // differs from john testing
	assert_eq!(eval_string("(sqrt 4)".into()), Ok(2.000000.into()));
	assert_eq!(eval_string("(sqrt 170.0)".into()), Ok(13.038405.into()));
	assert_eq!(eval_string("(sqrt 2)".into()), Ok(1.414214.into()));
	assert_eq!(eval_string("(sqrt 1 2)".into()), Err(EvalError::ArgCount));

	// cbrt
	assert_eq!(eval_string("(cbrt)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(cbrt 0)".into()), Ok(0.000000.into()));
	assert_eq!(eval_string("(cbrt 0.0)".into()), Ok(0.000000.into()));
	assert_eq!(eval_string("(cbrt -1)".into()), Ok((-1.000000).into()));
	assert_eq!(eval_string("(cbrt -1.0)".into()), Ok((-1.000000).into()));
	assert_eq!(eval_string("(cbrt 1)".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(cbrt 1.0)".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(cbrt 27)".into()), Ok(3.000000.into()));
	assert_eq!(eval_string("(cbrt 27.0)".into()), Ok(3.000000.into()));
	assert_eq!(eval_string("(cbrt 4)".into()), Ok(1.587401.into()));
	assert_eq!(eval_string("(cbrt 1 2)".into()), Err(EvalError::ArgCount));

	// hypot
	assert_eq!(eval_string("(hypot)".into()), Ok(0.0.into()));
	assert_eq!(eval_string("(hypot 1)".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(hypot 1.0)".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(hypot 3 4)".into()), Ok(5.000000.into()));
	assert_eq!(eval_string("(hypot -3 4)".into()), Ok(5.000000.into()));
	assert_eq!(eval_string("(hypot -30 -40.0)".into()), Ok(50.000000.into()));
	assert_eq!(eval_string("(hypot 4 4 7)".into()), Ok(9.000000.into()));
	assert_eq!(eval_string("(hypot 7.0 4 4.0)".into()), Ok(9.000000.into()));
	assert_eq!(eval_string("(hypot 12 13 14)".into()), Ok(22.561028.into()));
	assert_eq!(eval_string("(hypot 5 5 5)".into()), Ok(8.660254.into()));
	assert_eq!(eval_string("(hypot -5 -5.0 (sqrt 25))".into()), Ok(8.660254.into()));
	assert_eq!(eval_string("(hypot 0 0 0.0 -3 0 0 0 0 4 0.0 -0.0 12)".into()), Ok(13.000000.into()));

	// max
	assert_eq!(eval_string("(max)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(max 1)".into()), Ok(1.into()));
	assert_eq!(eval_string("(max -1)".into()), Ok((-1).into()));
	assert_eq!(eval_string("(max 1.0)".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(max 232311.121)".into()), Ok(232311.121000.into()));
	assert_eq!(eval_string("(max 1 2 3 4 5 6 7 8.0 9)".into()), Ok(9.into()));
	assert_eq!(eval_string("(max 1 2 25.0 -26.0 12)".into()), Ok(25.000000.into()));

	// min
	assert_eq!(eval_string("(min)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(min 1)".into()), Ok(1.into()));
	assert_eq!(eval_string("(min 0.0)".into()), Ok(0.000000.into()));
	assert_eq!(eval_string("(min 0)".into()), Ok(0.into()));
	assert_eq!(eval_string("(min -1 2 -3 4 -5 6)".into()), Ok((-5).into()));
	assert_eq!(eval_string("(min -1.0 -12.0 12)".into()), Ok((-12.000000).into()));

	// composition tests
	assert_eq!(eval_string("(exp (log 1))".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(exp2 (div 1 2.0))".into()), Ok(1.414214.into()));
	assert_eq!(eval_string("(cbrt (pow 3 3))".into()), Ok(3.000000.into()));
	assert_eq!(eval_string("(cbrt (pow 3 6))".into()), Ok(9.000000.into()));
	assert_eq!(eval_string("(log (exp (log (exp 1))))".into()), Ok(1.000000.into()));
	assert_eq!(eval_string("(sub (mult 1 2 3 4) (add 1 2 3 4))".into()), Ok(14.into()));
	assert_eq!(eval_string("(sub (mult 1 2 3 -4.0) (add -1 -2 -3 -4))".into()), Ok((-14.000000).into()));
	assert_eq!(eval_string("(hypot (sqrt (div 100 7.0)) (mult 6 (sqrt (div 100.0 7))))".into()), Ok(22.990681.into()));
	assert_eq!(eval_string("(hypot (sqrt (div 100 7.0)) (sqrt (mult 6 (div 100.0 7))))".into()), Ok(10.000000.into()));
	assert_eq!(eval_string("(add 1 (add 2 (add 3 (add 4 (add 5 (add 6 (add 7)))))))".into()), Ok(28.into()));
	assert_eq!(eval_string("(add 1 (add 2 (add 3 (add 4 (add 5 (add 6 (sub 0 -7.0)))))))".into()), Ok(28.000000.into()));
}

// https://github.com/dempseyucla/232_CILISP/blob/master/instructions/task_2.md
#[test]
fn task2() {
	assert_eq!(eval_string("x".into()), Err(EvalError::UnknownVariable));
	assert_eq!(eval_string("( (let (x 1) ) x )".into()), Ok(1.into()));
	// John says:
	// Here the symbol x is defined twice in the same scope. The second definition should be discarded, (and a warning should be printed stating as much) and the output of the access to x should be 1.
	//
	// I think it is okay to have re-definitions overwrite existing variables
	assert_eq!(eval_string("( (let (x 1) (x 2)) x )".into()), Ok(2.into()));
	assert_eq!(eval_string("( (let (x 1)) ( (let (x 2)) x ) )".into()), Ok(2.into()));
	assert_eq!(eval_string("( (let (x 1)) ( (let (y 2)) (add x y) ) )".into()), Ok(3.into()));
	assert_eq!(eval_string("( (let (a ( (let (b 2)) (add b 3) ))) a )".into()), Ok(5.into()));
	assert_eq!(eval_string("( (let (a ( (let (b 2)) (add b 3) ))) (add a b) )".into()), Err(EvalError::UnknownVariable));
	assert_eq!(eval_string("( (let (a 1) (b a)) ((let (a 2)) b ) )".into()), Ok(1.into()));
	assert_eq!(eval_string("( (let (b a)) ((let (a 2)) b ) )".into()), Err(EvalError::UnknownVariable));
	assert_eq!(eval_string("( (let (y 1) (x y)) ( (let (y 2) (c x)) x ) )".into()), Ok(1.into()));
	assert_eq!(eval_string("(add ((let (abc 1)) (sub 3 abc)) 4)".into()), Ok(6.into()));
	assert_eq!(eval_string("(mult ((let (a 1) (b 2)) (add a b)) (sqrt 2))".into()), Ok(4.242641.into()));
	assert_eq!(eval_string("(add ((let (a ((let (b 2)) (mult b (sqrt 10))))) (div a 2)) ((let (c 5)) (sqrt c)))".into()), Ok(5.398346.into()));
	assert_eq!(eval_string("((let (first (sub 5 1)) (second 2)) (add (pow 2 first) (sqrt second)))".into()), Ok(17.414214.into()));
	assert_eq!(eval_string("((let (abc 1)) (sub ((let (abc 2) (de 3)) (add abc de)) abc))".into()), Ok(4.into()));
}

// https://github.com/dempseyucla/232_CILISP/blob/master/instructions/task_3.md
#[test]
fn task3() {
	// john has the type named double I named it float
	assert_eq!(eval_string("((let (int a 1.25))(add a 1))".into()), Ok(2.into()));
	assert_eq!(eval_string("((let (float a 5))(add a 25))".into()), Ok(30.0.into()));
	assert_eq!(eval_string("((let (float $_1 (add 1 2))) (mult $_1 3))".into()), Ok(9.0.into()));
}

// https://github.com/dempseyucla/232_CILISP/blob/master/instructions/task_4.md
#[test]
fn task4() {
	assert_eq!(eval_string("(print)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(print 1)".into()), Ok(1.into()));
	assert_eq!(eval_string("(print 1 2)".into()), Err(EvalError::ArgCount));
	assert_eq!(eval_string("(add 1 (print 2) )".into()), Ok(3.into()));

	// John's tests are more of an example Here
	// assert_eq!(eval_string("(rand)".into()), Ok(0.000008.into()));
	// assert_eq!(eval_string("(rand)".into()), Ok(0.131538.into()));
	// assert_eq!(eval_string("(rand)".into()), Ok(0.755605.into()));
	// assert_eq!(eval_string("(rand)".into()), Ok(0.458650.into()));
	// assert_eq!(eval_string("(rand)".into()), Ok(0.532767.into()));
	// assert_eq!(eval_string("(rand)".into()), Ok(0.218959.into()));
	// assert_eq!(eval_string("(rand)".into()), Ok(0.047045.into()));
	// assert_eq!(eval_string("(rand)".into()), Ok(0.678865.into()));
	// assert_eq!(eval_string("(rand)".into()), Ok(0.679296.into()));
	// assert_eq!(eval_string("(rand)".into()), Ok(0.934693.into()));

	// TODO: figure out a way to do read tests
	// assert_eq!(eval_string("(read)".into()), NEXT);
	// read :: 1
	// Integer : 1
	//
	// assert_eq!(eval_string("(read)".into()), NEXT);
	// read :: asdf
	// WARNING: Invalid read entry! NAN returned!
	// Double : nan
	//
	// assert_eq!(eval_string("(read)".into()), NEXT);
	// read :: .5
	// WARNING: Invalid read entry! NAN returned!
	// Double : nan
	//
	// assert_eq!(eval_string("(read)".into()), NEXT);
	// read :: -5.5
	// Double : -5.500000
	//
	// assert_eq!(eval_string("(add (read) (read))".into()), NEXT);
	// read :: 10
	// read :: -10
	// Integer : 0

	assert_eq!(eval_string("(equal 0 0)".into()), Ok(1.into()));
	assert_eq!(eval_string("(equal 0 0.0)".into()), Ok(1.into()));
	assert_eq!(eval_string("(equal 0 0.0001)".into()), Ok(0.into()));
	assert_eq!(eval_string("(less 0 0)".into()), Ok(0.into()));
	assert_eq!(eval_string("(less -1 0)".into()), Ok(1.into()));
	assert_eq!(eval_string("(less 0 -0.00001)".into()), Ok(0.into()));
	assert_eq!(eval_string("(greater 0 1)".into()), Ok(0.into()));
	assert_eq!(eval_string("(greater 1 0)".into()), Ok(1.into()));
	assert_eq!(eval_string("(greater 0 0.0)".into()), Ok(0.into()));
	assert_eq!(eval_string("( ( let (x 0) (y 1) ) (less x y) )".into()), Ok(1.into()));
	assert_eq!(eval_string("(cond 0 5 6)".into()), Ok(6.into()));
	assert_eq!(eval_string("(cond 1 5 6)".into()), Ok(5.into()));
	assert_eq!(eval_string("(cond (less 0 1) 5 6)".into()), Ok(5.into()));
	assert_eq!(eval_string("(cond (less 1 0) 5 6)".into()), Ok(6.into()));

	// TODO: figure out a way to test these
	// assert_eq!(eval_string("( ( let (x (read)) (y (read)) ) (add (print x) (print x) (print y) (print y)) )".into()), NEXT);
	// read :: -17.2
	// Double : -17.200000
	// Double : -17.200000
	// read :: +127
	// Integer : 127
	// Integer : 127
	// Double : 219.600000
	//
	// assert_eq!(eval_string("( ( let (x (rand)) ) (add (print x) (print x) ) )".into()), NEXT);
	// Double : 0.383502
	// Double : 0.383502
	// Double : 0.767004
}

// https://github.com/dempseyucla/232_CILISP/blob/master/instructions/task_5.md
#[test]
fn task5() {
assert_eq!(eval_string("( (let (int integerAdd lambda (x y) (add x y))) (integerAdd 1.495 1.495) )".into()), Ok(2.into()));
assert_eq!(eval_string("( (let (x 1.495) (int x lambda (a b) (add a b))) (x x x) )".into()), Ok(2.into()));
assert_eq!(eval_string("( (let (double myFunc lambda (x y) (mult (add x 5) (sub y 2)))) (sub (myFunc 3 5) 2) )".into()), Ok(22.000000.into()));
assert_eq!(eval_string("( (let (f lambda (x y) (add x y))) (f (sub 5 2) (mult 2 3)) )".into()), Ok(9.into()));
assert_eq!(eval_string("( (let (int a 1) (f lambda (x y) (add x y))) (f 2 (f a 3)) )".into()), Ok(6.into()));

// can't really test this but it should display 2 random numbers and their sum
// assert_eq!(eval_string("( (let (x lambda () (rand))) (add (print (x)) (print (x))) )".into()), HERE);

assert_eq!(eval_string("((let (double gcd lambda (x y) (cond (greater y x) (gcd y x) (cond (equal y 0) x (gcd y (remainder x y)))))) (gcd 95.5 55))".into()), Ok(0.500000.into()));
}
