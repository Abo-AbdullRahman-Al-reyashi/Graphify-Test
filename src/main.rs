
mod calculator;
mod report;
mod validator;

use report::generate_report;

fn main() {
    let values = vec![10, 20, 30, 40];

    let result = generate_report(&values);

    println!("{}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_main_executes_successfully() {
        main();
    }
}
