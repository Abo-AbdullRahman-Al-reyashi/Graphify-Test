
mod calculator;
mod report;
mod validator;

use report::generate_report;

fn main() {
    let values = vec![10, 20, 30, 40];

    let result = generate_report(&values);

    println!("{}", result);
}
