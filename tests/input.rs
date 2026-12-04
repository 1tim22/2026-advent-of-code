use day_3::*;
use std::fs;

#[test]
fn integration_test() {
    let path = parse_map(
        fs::read_to_string("input.txt").expect("Failed to access file.")
    );

    assert_eq!(322, count_squares(path));
}
