use crate::matrix::Matrix;
use crate::helpers::error::MatrixError;
use crate::matrix::sum_difference::SumDifference;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Subtraction;

impl SumDifference for Subtraction {
	fn combine_elements(left: isize, right: isize) -> Result<isize, MatrixError> {
        return Ok(left - right);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_combine_elements() {
        assert_eq!(Subtraction::combine_elements(10, 7), Ok(3));
    }

    #[test]
    fn can_operate_successfully() {
        let left_matrix: Matrix = Matrix {
            rows: 2,
            columns: 2,
            data: vec![1, 2, 3, 4],
        };

        let right_matrix: Matrix = Matrix {
            rows: 2,
            columns: 2,
            data: vec![4, 3, 2, 1],
        };

        let result: Matrix = Matrix {
            rows: 2,
            columns: 2,
            data: vec![-3, -1, 1, 3],
        };

        assert_eq!(Subtraction::operate(&left_matrix, &right_matrix), Ok(result));
    }
}