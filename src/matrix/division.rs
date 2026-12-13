use crate::matrix::product_quotient::ProductQuotient;
use crate::helpers::error::MatrixError;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Division;

impl ProductQuotient for Division {
	fn combine_elements(left: isize, right: isize) -> Result<isize, MatrixError> {
		if right == 0 {
			return Err(MatrixError::DivisionByZero);
		}
		return Ok(left / right);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn can_combine_elements() {
		assert_eq!(Division::combine_elements(10, 2), Ok(5));
		assert_eq!(Division::combine_elements(2, 10), Ok(0));
	}

	#[test]
	fn cant_combine_by_elements_with_divisor_zero() {
		assert_eq!(Division::combine_elements(10, 0), Err(MatrixError::DivisionByZero));
	}
}