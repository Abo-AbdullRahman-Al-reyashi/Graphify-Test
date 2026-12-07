
use crate::validator::{is_non_negative, validate_numbers};

pub fn calculate_total(values: &[i64]) -> Result<i64, String> {
    validate_numbers(values)?;

    let total = values
        .iter()
        .filter(|&&value| is_non_negative(value))
        .sum();

    Ok(total)
}
