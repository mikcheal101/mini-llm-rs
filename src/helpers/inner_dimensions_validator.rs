use crate::matrix::Matrix;
use crate::helpers::error::MatrixError; 

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct InnerDimensionsValidator;

impl InnerDimensionsValidator {
	pub fn validate(left_matrix: &Matrix, right_matrix: &Matrix) -> Result<(), MatrixError> {
		
		if !left_matrix.has_valid_data_len() || !right_matrix.has_valid_data_len() {
			return Err(MatrixError::InvalidDataLength);
		}

		if left_matrix.columns != right_matrix.rows {
			return Err(MatrixError::DimensionMismatch);
		}

		return Ok(());
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn validate_compatible_matrix() {
		let left_matrix: Matrix = Matrix {
			rows: 2, 
			columns: 2,
			data: vec![1, 2, 3, 4],
		};

		let right_matrix: Matrix = Matrix {
			rows: 2,
			columns: 2,
			data: vec![5, 6, 7, 8],
		};

		assert_eq!(InnerDimensionsValidator::validate(&left_matrix, &right_matrix), Ok(()));
	}

	#[test]
	fn validate_wrong_dimensions_matrix() {
		let left_matrix: Matrix = Matrix {
			rows: 2,
			columns: 3,
			data: vec![1, 3, 5, 7, 9, 11],
		};

		let right_matrix: Matrix = Matrix {
			rows: 1,
			columns: 2,
			data: vec![13, 15],
		};

		assert_eq!(InnerDimensionsValidator::validate(&left_matrix, &right_matrix), Err(MatrixError::DimensionMismatch));
	}

	#[test]
	fn validate_matrix_left_invalid_data_len() {
		let left_matrix: Matrix = Matrix {
			rows: 2,
			columns: 3,
			data: vec![1, 3, 5, 7, 9, 11, 13],
		};

		let right_matrix: Matrix = Matrix {
			rows: 1,
			columns: 2,
			data: vec![13, 15],
		};

		assert_eq!(InnerDimensionsValidator::validate(&left_matrix, &right_matrix), Err(MatrixError::InvalidDataLength));
	}

	#[test]
	fn validate_matrix_right_invalid_data_len() {
		let left_matrix: Matrix = Matrix {
			rows: 2,
			columns: 3,
			data: vec![1, 3, 5, 7, 9, 11],
		};

		let right_matrix: Matrix = Matrix {
			rows: 1,
			columns: 2,
			data: vec![13, 15, 17],
		};

		assert_eq!(InnerDimensionsValidator::validate(&left_matrix, &right_matrix), Err(MatrixError::InvalidDataLength));
	}

	#[test]
	fn validate_matrix_both_invalid_data_len() {
		let left_matrix: Matrix = Matrix {
			rows: 2,
			columns: 3,
			data: vec![1, 3, 5, 7, 9, 11, 13],
		};

		let right_matrix: Matrix = Matrix {
			rows: 1,
			columns: 2,
			data: vec![13, 15, 17],
		};

		assert_eq!(InnerDimensionsValidator::validate(&left_matrix, &right_matrix), Err(MatrixError::InvalidDataLength));
	}
}