mod matrix;
mod helpers;

use crate::matrix::product_quotient::ProductQuotient;
use crate::matrix::Matrix;
use crate::helpers::error::MatrixError;
use crate::matrix::multiplication::Multiplication;

fn main() {
    let left_matrix: Matrix = Matrix {
        rows: 2,
        columns: 2,
        data: vec![1, 3, 2, 4],
    };

    let right_matrix: Matrix = Matrix {
        rows: 2,
        columns: 2,
        data: vec![10, 30, 20, 40],
    };

    let multiplied_result: Result<Matrix, MatrixError> = Multiplication::operate(&left_matrix, &right_matrix);
    let multiplied_matrix: Matrix = multiplied_result.expect("Error!");
    dbg!(multiplied_matrix);
}