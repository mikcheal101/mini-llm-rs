use crate::matrix::multiplication::Multiplication;
use crate::matrix::addition::Addition;
use crate::matrix::subtraction::Subtraction;

pub trait MatrixOperation {
	const NAME: &'static str;
}

impl MatrixOperation for Addition {
	const NAME: &'static str = "Addition";
}

impl MatrixOperation for Subtraction {
	const NAME: &'static str = "Subtraction";
}

impl MatrixOperation for Multiplication {
	const NAME: &'static str = "Multiplication";
}

pub fn operation_name<T: MatrixOperation>() -> &'static str {
	return T::NAME;
}