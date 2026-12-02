use day_2::*;
use std::fs;

#[test]
fn test_examples() {
    let path0 = parse_waypoints("obbvb".to_string());
    let path1 = parse_waypoints("roygbv".to_string());
    let path2 = parse_waypoints("vbgyor".to_string());
    let path3 = parse_waypoints("vvvvvv".to_string());

    assert_eq!(16, traverse_waypoints(path0));
    assert_eq!(11, traverse_waypoints(path1));
    assert_eq!(30, traverse_waypoints(path2));
    assert_eq!(35, traverse_waypoints(path3));
}

#[test]
fn test_input() {
    let path = parse_waypoints(
        fs::read_to_string("input.txt").expect("Failed to access file.")
    );

    assert_eq!(3485, traverse_waypoints(path));
}
