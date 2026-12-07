
use crate::calculator::calculate_total;

pub fn generate_report(values: &[i64]) -> String {
    match calculate_total(values) {
        Ok(total) => format!("Calculation successful. Total: {}", total),
        Err(error) => format!("Calculation failed: {}", error),
    }
}
