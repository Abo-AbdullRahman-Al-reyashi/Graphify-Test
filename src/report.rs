
use crate::calculator::calculate_total;

pub fn generate_report(values: &[i64]) -> String {
    match calculate_total(values) {
        Ok(total) => format!("Calculation successful. Total: {}", total),
        Err(error) => format!("Calculation failed: {}", error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_report_success() {
        let values = vec![10, 20, 30, 40];
        let result = generate_report(&values);

        assert_eq!(result, "Calculation successful. Total: 100");
    }

    #[test]
    fn test_generate_report_empty_input() {
        let values: Vec<i64> = vec![];
        let result = generate_report(&values);

        assert_eq!(result, "Calculation failed: Input cannot be empty");
    }
}
