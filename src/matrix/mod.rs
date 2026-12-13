pub mod addition;
pub mod subtraction;
pub mod multiplication;
pub mod division;
pub mod product_quotient;
pub mod sum_difference;
pub mod transpose;
pub mod identity;

use std::fmt;

use crate::helpers::error::MatrixError;

/// Represents a 2D mathematical matrix stored in a flat, 1D vector (row-major order).
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub columns: usize,
    pub data: Vec<isize>,
}


impl Matrix {
    
    /// Checks that the matrix is non-empty and that `data.len()` matches `rows * columns`.
    pub fn has_valid_data_len(&self) -> bool {
        
        if self.rows == 0 || self.columns == 0 {
            return false;
        }

        return self.matrix_size() == self.data.len();
    }


    /// Calculates the total number of elements expected in the matrix.
    /// On over or under flow it returns usize::MAX 
    pub fn matrix_size(&self) -> usize {
        match self.rows.checked_mul(self.columns) {
            Some(size) => size,
            None => usize::MAX,
        }
    }

    // fetch the value from a matrix via the indices
    pub fn get_value_from_index(&self, row: usize, column: usize) -> Result<isize, MatrixError> {
        if row >= self.rows || column >= self.columns {
            return Err(MatrixError::IndexOutOfBounds);
        } 

        // get the index for the vector
        let index: usize = self.columns
            .checked_mul(row)
            .and_then(|offset| offset.checked_add(column))
            .ok_or(MatrixError::IndexOutOfBounds)?;

        match self.data.get(index) {
            Some(value) => Ok(*value),
            None => Err(MatrixError::IndexOutOfBounds),
        }
    }
}

impl fmt::Display for Matrix {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(formatter, "Matrix ({} x {})", self.rows, self.columns)?;

        for row in 0..self.rows {
            write!(formatter, "[")?;

            for column in 0..self.columns {
                
                let value: isize = self
                    .get_value_from_index(row, column)
                    .map_err(|_| fmt::Error)?;

                write!(formatter, "{:>5}", value)?;

                if column + 1 < self.columns {
                    write!(formatter, " ")?;
                }
            }

            writeln!(formatter, "]")?;
        }

        return Ok(());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_has_valid_data_len() {
        let matrix: Matrix = Matrix {
            rows: 1,
            columns: 2,
            data: vec![1, 2],
        };

        assert_eq!(matrix.has_valid_data_len(), true);
    }

    #[test]
    fn validate_has_not_valid_data_len() {
        let matrix: Matrix = Matrix {
            rows: 1,
            columns: 3,
            data: vec![1, 2],
        };

        assert_eq!(matrix.has_valid_data_len(), false);
    }

    #[test]
    fn calculate_matrix_size() {
        let matrix: Matrix = Matrix {
            rows: 2,
            columns: 3,
            data: vec![1, 2, 3, 4, 5, 6],
        };

        assert_eq!(matrix.matrix_size(), 6);
    }

    #[test]
    fn can_get_valid_value_from_index() {
        let matrix: Matrix = Matrix {
            rows: 2,
            columns: 2,
            data: vec![1, 2, 3, 4],
        };

        assert_eq!(matrix.get_value_from_index(1, 0), Ok(3));
        assert_eq!(matrix.get_value_from_index(0, 1), Ok(2));
    }

    #[test]
    fn on_by_one_matrix_works() {
        let matrix: Matrix = Matrix {
            rows: 1,
            columns: 1,
            data: vec![42],
        };

        assert_eq!(matrix.has_valid_data_len(), true);
        assert_eq!(matrix.matrix_size(), 1);
        assert_eq!(matrix.get_value_from_index(0, 0), Ok(42));
    }

    #[test]
    fn empty_data_is_invalid() {
        let matrix: Matrix = Matrix {
            rows: 1,
            columns: 1,
            data: vec![],
        };

        assert_eq!(matrix.has_valid_data_len(), false);
    }

    #[test]
    fn zero_rows_is_invalid_with_empty_data() {
        let matrix: Matrix = Matrix {
            rows: 0,
            columns: 10,
            data: vec![],
        };

        assert_eq!(matrix.matrix_size(), 0);
        assert_eq!(matrix.has_valid_data_len(), false);
    }
    
    #[test]
    fn index_is_equal_to_out_of_bounds() {
        let matrix: Matrix = Matrix {
            rows: 2,
            columns: 2,
            data: vec![1, 2, 3, 4],
        };

        assert_eq!(matrix.get_value_from_index(2, 1), Err(MatrixError::IndexOutOfBounds));
        assert_eq!(matrix.get_value_from_index(0, 2), Err(MatrixError::IndexOutOfBounds));
        assert_eq!(matrix.get_value_from_index(2, 2), Err(MatrixError::IndexOutOfBounds));
    }

    #[test]
    fn large_dimension_report_no_size() {
        let matrix: Matrix = Matrix {
            rows: usize::MAX,
            columns: 10,
            data: vec![],
        };

        assert_eq!(matrix.has_valid_data_len(), false);
    }
}