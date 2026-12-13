use crate::matrix::Matrix;
use crate::matrix::sum_difference::SumDifference;
use crate::helpers::error::MatrixError;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Addition;

impl SumDifference for Addition {
	fn combine_elements(left: isize, right: isize) -> Result<isize, MatrixError> {
        return Ok(left + right);
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_combine_elements() {
        assert_eq!(Addition::combine_elements(2, 4), Ok(6));
        assert_eq!(Addition::combine_elements(-2, 4), Ok(2));
    }

    #[test]
    fn can_operate() {
        let left_matrix: Matrix = Matrix {
            rows: 2,
            columns: 2,
            data: vec![1, 2, 10, 10],
        };

        let right_matrix: Matrix = Matrix {
            rows: 2,
            columns: 2,
            data: vec![2, 2, 10, 10],
        };

        let result: Matrix = Matrix {
            rows: 2,
            columns: 2,
            data: vec![3, 4, 20, 20],
        };

        assert_eq!(Addition::operate(&left_matrix, &right_matrix), Ok(result));
    }
}