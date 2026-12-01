use day_1::*;
use std::fs;

#[test]
fn test_input() {
    let mut pairs = parse_input(
        fs::read_to_string("input.txt").expect("Failed to access file.")
    );

    // Snag the top three elements
    pairs.truncate(3);

    // Calculate the product of the top three keys
    assert_eq!(539944710, pairs.keys().product::<u32>());
}
