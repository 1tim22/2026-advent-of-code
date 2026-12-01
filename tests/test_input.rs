use day_1::*;
use std::fs;

#[test]
fn test_input() {
    let mut set = parse_input(
        fs::read_to_string("input.txt").expect("Failed to access file.")
    );

    // Snag the top three elements
    set.truncate(3);

    // Calculate the product of the top three keys
    assert_eq!(399060480, set.keys().product::<u32>());
}
