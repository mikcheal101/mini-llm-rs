use crate::helpers::error::MatrixError;
use crate::matrix::Matrix;
use crate::helpers::matching_dimensions_validator::MatchingDimensionsValidator;

pub trait SumDifference {
	fn combine_elements(left: isize, right: isize) -> Result<isize, MatrixError>;

	fn operate(left_matrix: &Matrix, right_matrix: &Matrix) -> Result<Matrix, MatrixError> {
		MatchingDimensionsValidator::validate(left_matrix, right_matrix)?;

		// Pre-allocate capacity to avoid unnecessary memory reallocations during the loop
        let mut result_data: Vec<isize> = Vec::with_capacity(left_matrix.matrix_size());

        // Iterate over every element in the first matrix along with its flat index
        for (index, value) in left_matrix.data.iter().enumerate() {
            // Safely retrieve the corresponding element from the second matrix
            let rhs = right_matrix.data
                .get(index)
                .ok_or(MatrixError::IndexOutOfBounds)?;

            result_data.push(Self::combine_elements(*value, *rhs)?);
        }

        // Return the new matrix, inheriting `rows` and `columns` from `left_matrix`
        return Ok(Matrix {
            data: result_data,
            rows: left_matrix.rows,
            columns: left_matrix.columns,
        });
	}
}