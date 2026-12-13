use crate::helpers::error::MatrixError;
use crate::matrix::Matrix;
use crate::helpers::inner_dimensions_validator::InnerDimensionsValidator;

pub trait ProductQuotient {
	fn combine_elements(left: isize, right: isize) -> Result<isize, MatrixError>;

	fn operate(left_matrix: &Matrix, right_matrix: &Matrix) -> Result<Matrix, MatrixError> {
		InnerDimensionsValidator::validate(left_matrix, right_matrix)?;

		let mut final_matrix: Matrix = Matrix {
			rows: left_matrix.rows,
			columns: right_matrix.columns,
			data: vec![0; left_matrix.rows * right_matrix.columns],
		};

		let mut position: usize = 0;
		for row in 0..final_matrix.rows {
			for column in 0..final_matrix.columns {
				let mut computation: isize = 0;
				for x in 0..left_matrix.columns {
					let left_matrix_value: isize = left_matrix
						.get_value_from_index(row, x)?;
					let right_matrix_value: isize = right_matrix
						.get_value_from_index(x, column)?;

					computation += Self::combine_elements(left_matrix_value, right_matrix_value)?;
				}
				final_matrix.data[position] = computation;
				position += 1;
			}
		}

		return Ok(final_matrix);
	}
}
