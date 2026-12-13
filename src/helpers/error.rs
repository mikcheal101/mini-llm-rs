#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum MatrixError {
	DimensionMismatch,
	InvalidDataLength,
	IndexOutOfBounds,
	DivisionByZero,
}