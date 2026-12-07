
# Graphify Rust Test

A small Rust project created to test Graphify code analysis.

## Project Structure

- `src/main.rs`: Application entry point.
- `src/calculator.rs`: Calculation functions.
- `src/validator.rs`: Input validation functions.
- `src/report.rs`: Report generation.
- `Cargo.toml`: Rust project configuration.

## Call Relationships

main
  -> generate_report
      -> calculate_total
          -> validate_numbers
          -> is_non_negative

## Graphify Test Objectives

1. Identify Rust functions and modules.
2. Analyze imports and dependencies.
3. Trace function call paths.
4. Identify callers and callees.
5. Analyze the impact of changing a function.


