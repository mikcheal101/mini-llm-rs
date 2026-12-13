use crate::helpers::error::MatrixError;

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ModelError {
	Matrix(MatrixError),
	EmptyInput,
	NonFiniteValue,
	EmptyVocabulary,
	InvalidbatchSize,
	UnknownToken { token: String },
	ShapeMismatch { expected: Vec<usize>, found: Vec<usize> },
	SequenceTooLong { sequence_length: usize, block_size: usize }
}

impl From <MatrixError> for ModelError {
	fn from(error: Matrix) -> Self {
		return ModelError::MatrixError(error);
	}
}