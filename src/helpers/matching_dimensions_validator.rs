use crate::matrix::Matrix;
use crate::helpers::error::MatrixError;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct MatchingDimensionsValidator;

impl MatchingDimensionsValidator {
	/// Validates that two matrices share identical dimensions and valid, non-empty data lengths.
    pub fn validate(left_matrix: &Matrix, right_matrix: &Matrix) -> Result<(), MatrixError> {
        
        // Verify that neither matrix is empty and both have valid internal data lengths.
        if !(left_matrix.has_valid_data_len() && right_matrix.has_valid_data_len()) {
            return Err(MatrixError::InvalidDataLength);
        }

        // Ensure both matrices have the exact same number of rows
        if left_matrix.rows != right_matrix.rows {
            return Err(MatrixError::DimensionMismatch);
        }

        // Ensure both matrices have the exact same number of columns.
        if left_matrix.columns != right_matrix.columns {
            return Err(MatrixError::DimensionMismatch);
        }

        return Ok(());
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_matching_dimentsions() {
        let left_matrix: Matrix = Matrix {
            rows: 1,
            columns: 2,
            data: vec![1, 2],
        };

        let right_matrix: Matrix = Matrix {
            rows: 1,
            columns: 2,
            data: vec![1, 2],
        };

        assert_eq!(MatchingDimensionsValidator::validate(&left_matrix, &right_matrix), Ok(()));
    }

    #[test]
    fn has_unmatching_columns() {
        let left_matrix: Matrix = Matrix {
            rows: 1,
            columns: 3,
            data: vec![1, 2, 3],
        };

        let right_matrix: Matrix = Matrix {
            rows: 1,
            columns: 2,
            data: vec![1, 2],
        };

        assert_eq!(MatchingDimensionsValidator::validate(&left_matrix, &right_matrix), Err(MatrixError::DimensionMismatch));
    }

    #[test]
    fn has_unmatching_rows() {
        let left_matrix: Matrix = Matrix {
            rows: 2,
            columns: 2,
            data: vec![1, 4, 6, 8],
        };

        let right_matrix: Matrix = Matrix {
            rows: 1,
            columns: 2,
            data: vec![1, 2],
        };

        assert_eq!(MatchingDimensionsValidator::validate(&left_matrix, &right_matrix), Err(MatrixError::DimensionMismatch));
    }

    #[test] 
    fn has_valid_data_length() {
        let left_matrix: Matrix = Matrix {
            rows: 2,
            columns: 2,
            data: vec![1, 2, 4, 5],
        };

        let right_matrix: Matrix = Matrix {
            rows: 1,
            columns: 2,
            data: vec![],
        };

        assert_eq!(MatchingDimensionsValidator::validate(&left_matrix, &right_matrix), Err(MatrixError::InvalidDataLength));
    }
}