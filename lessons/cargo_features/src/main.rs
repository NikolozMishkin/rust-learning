use math::statistics;
use math::welcome;

fn main() {
    welcome(1, 0);
    println!(
        "Mean: {:?}",
        math::statistics::mean(&[4.0, 5.0, 6.0, 2.0, 0.3, 0.5])
    );
}
