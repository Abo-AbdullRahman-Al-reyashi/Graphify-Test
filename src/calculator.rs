
use crate::validator::{is_non_negative, validate_numbers};

pub fn calculate_total(values: &[i64]) -> Result<i64, String> {
    validate_numbers(values)?;

    let total = values
        .iter()
        .filter(|&&value| is_non_negative(value))
        .sum();

    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_total_success() {
        let values = vec![10, 20, 30, 40];

        let result = calculate_total(&values);

        assert_eq!(result, Ok(100));
    }

    #[test]
    fn test_calculate_total_empty_input() {
        let values: Vec<i64> = vec![];

        let result = calculate_total(&values);

        assert!(result.is_err());
    }
}
