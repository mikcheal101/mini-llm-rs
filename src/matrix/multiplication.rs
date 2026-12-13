use crate::matrix::product_quotient::ProductQuotient;
use crate::helpers::error::MatrixError;
use crate::matrix::Matrix;
use crate::helpers::matching_dimensions_validator::MatchingDimensionsValidator;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Multiplication;

impl Multiplication {

	pub fn scalar(number: isize, matrix_ref: &Matrix) -> Result<Matrix, MatrixError>  {
		if matrix_ref.matrix_size() == 0 {
			return Err(MatrixError::InvalidDataLength);
		}

		let mut result: Matrix = Matrix {
			rows: matrix_ref.rows,
			columns: matrix_ref.columns,
			data: vec![0; matrix_ref.matrix_size()]
		};

		for index in 0..matrix_ref.matrix_size() {
			let multiplyer: &isize = matrix_ref.data
				.get(index)
				.ok_or(MatrixError::IndexOutOfBounds)?;

			let value: isize = number
				.checked_mul(*multiplyer)
				.ok_or(MatrixError::InvalidDataLength)?;
			
			result.data[index] = value;
		}

		return Ok(result);
	}

	pub fn hadamard(lhs: &Matrix, rhs: &Matrix) -> Result<Matrix, MatrixError> {
		MatchingDimensionsValidator::validate(lhs, rhs)?;

		
		let mut data: Vec<isize> = Vec::with_capacity(lhs.matrix_size());

		for (left, right) in lhs.data.iter().zip(rhs.data.iter()) {
			data
				.push(left
					.checked_mul(*right)
					.ok_or(MatrixError::InvalidDataLength)?);
		}

		
		return Ok(Matrix {
			rows: lhs.rows,
			columns: lhs.columns,
			data,
		});
	}
}

impl ProductQuotient for Multiplication {
	fn combine_elements(left: isize, right: isize) -> Result<isize, MatrixError> {
		return Ok(left * right);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn can_combine_elements() {
		assert_eq!(Multiplication::combine_elements(2, 3), Ok(6));
		assert_eq!(Multiplication::combine_elements(0, 1000), Ok(0))
	}

	#[test]
	fn can_operate_successfully() {
		let left_matrix: Matrix = Matrix {
			rows: 1,
			columns: 2,
			data: vec![1, 2]
		};

		let right_matrix: Matrix = Matrix {
			rows: 2, 
			columns: 1,
			data: vec![3, 10]
		};

		let final_matrix: Matrix = Matrix {
			rows: 1,
			columns: 1,
			data: vec![23]
		};

		assert_eq!(Multiplication::operate(&left_matrix, &right_matrix), Ok(final_matrix));
	}

	#[test]
	fn can_multiply_scalar() {
		let number: isize = 10;
		let matrix: Matrix = Matrix {
			rows: 2,
			columns: 2,
			data: vec![1, 2, 3, 4],
		};

		let result: Matrix = Matrix {
			rows: 2,
			columns: 2,
			data: vec![10, 20, 30, 40],
		};

		assert_eq!(Multiplication::scalar(number, &matrix), Ok(result));
	}

	#[test]
	fn fails_when_empty_matrix() {
		let number: isize = 10;
		let matrix: Matrix = Matrix {
			rows: 0,
			columns: 0,
			data: vec![],
		};

		assert_eq!(Multiplication::scalar(number, &matrix), Err(MatrixError::InvalidDataLength));
	}

	#[test]
	fn can_hadamard() {
		let left_matrix: Matrix = Matrix {
			rows: 2,
			columns: 2,
			data: vec![1, 2, 3, 4],
		};

		let right_matrix: Matrix = Matrix {
			rows: 2,
			columns: 2,
			data: vec![10, 20, 30, 40],
		};

		let result: Matrix = Matrix {
			rows: 2,
			columns: 2,
			data: vec![10, 40, 90, 160],
		};

		assert_eq!(Multiplication::hadamard(&left_matrix, &right_matrix), Ok(result));
	}

	#[test]
	fn hadamard_fails_with_wrong_dimensions() {
		let left_matrix: Matrix = Matrix {
			rows: 1,
			columns: 2,
			data: vec![1, 2],
		};

		let right_matrix: Matrix = Matrix {
			rows: 2,
			columns: 2,
			data: vec![10, 20, 30, 40],
		};

		assert_eq!(Multiplication::hadamard(&left_matrix, &right_matrix), Err(MatrixError::DimensionMismatch));
	}
}
