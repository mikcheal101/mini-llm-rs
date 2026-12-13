use crate::matrix::Matrix;
use crate::helpers::error::MatrixError;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Transpose;

impl Transpose {

	fn transpose(matrix_ref: &Matrix) -> Result<Matrix, MatrixError> {
		if !matrix_ref.has_valid_data_len() {
			return Err(MatrixError::InvalidDataLength);
		}

		let mut result: Matrix = Matrix {
			rows: matrix_ref.columns,
			columns: matrix_ref.rows,
			data: vec![0; matrix_ref.matrix_size()],
		};

		for row in 0..matrix_ref.rows {
			for column in 0..matrix_ref.columns {
				let value: isize = matrix_ref.get_value_from_index(row, column)?;
				result.data[column * matrix_ref.rows + row] = value;
			}
		}

		return Ok(result);
	}
}


mod tests {
	use super::*;

	#[test]
	fn can_transpose() {
		let matrix: Matrix = Matrix {
			rows: 2,
			columns: 3,
			data: vec![2, 4, 6, 8, 10, 12],
		};

		let result: Matrix = Matrix {
			rows: 3,
			columns: 2,
			data: vec![2, 8, 4, 10, 6, 12],
		};

		assert_eq!(Transpose::transpose(&matrix), Ok(result));
	}

	#[test]
	fn can_fail_on_invalid_data_length() {
		let matrix: Matrix = Matrix {
			rows: 2,
			columns: 3,
			data: vec![2, 4, 6, 8],
		};

		assert_eq!(Transpose::transpose(&matrix), Err(MatrixError::InvalidDataLength));
	}
}