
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

pub fn is_non_negative(value: i64) -> bool {
    value >= 0
}
