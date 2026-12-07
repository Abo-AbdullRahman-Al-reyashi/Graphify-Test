
pub fn validate_numbers(values: &[i64]) -> Result<(), String> {
    if values.is_empty() {
        return Err("Input cannot be empty".to_string());
    }

    for (index, value) in values.iter().enumerate() {
        if !is_non_negative(*value) {
            return Err(format!("Invalid value at index {}", index));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_numbers_success() {
        let values = vec![10, 20, 30];

        let result = validate_numbers(&values);

        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_numbers_negative_value() {
        let values = vec![10, -5, 30];

        let result = validate_numbers(&values);

        assert!(result.is_err());
    }

    #[test]
    fn test_validate_numbers_empty_input() {
        let values: Vec<i64> = vec![];

        let result = validate_numbers(&values);

        assert!(result.is_err());
    }
}

pub fn is_non_negative(value: i64) -> bool {
    value >= 0
}
