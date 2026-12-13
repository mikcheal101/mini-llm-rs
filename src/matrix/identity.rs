use crate::matrix::Matrix;
use crate::helpers::error::MatrixError;

#[derive(Clone, PartialEq, Eq)]
pub struct Identity;

impl Identity {
	pub fn new(side: usize) -> Result<Matrix, MatrixError> {
		if side == 0 {
			return Err(MatrixError::InvalidDataLength);
		}

		let size: usize = side
			.checked_mul(side)
			.ok_or(MatrixError::InvalidDataLength)?;

		let mut result: Matrix = Matrix {
			rows: side,
			columns: side,
			data: vec![0; size],
		};

		for row in 0..side {
			for column in 0..side {
				if row == column {
					result.data[row * side + column] = 1;
				}
			}
		}

		return Ok(result);
	}
}

mod tests {
	use super::*;

	#[test]
	fn can_generate_identity_matrix() {
		let matrix: Matrix = Matrix {
			rows: 3,
			columns: 3,
			data: vec![1, 0, 0, 0, 1, 0, 0, 0, 1],
		};

		assert_eq!(Identity::new(3), Ok(matrix));
	}



	#[test]
	fn can_fail_to_generate_identity_matrix_with_zero() {
		assert_eq!(Identity::new(0), Err(MatrixError::InvalidDataLength));
	}
}