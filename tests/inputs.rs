use day_2::*;
use std::fs;

#[test]
fn test_examples() {
    let path0 = sort_waypoints(
        parse_waypoints("rybryb".to_string())
    );
    let path1 = sort_waypoints(
        parse_waypoints("vrvbvg".to_string())
    );
    let path2 = sort_waypoints(
        parse_waypoints("groovyyoyo".to_string())
    );
    let path3 = sort_waypoints(
        parse_waypoints("roygbvroygbvroygbv".to_string())
    );

    assert_eq!(32, traverse_waypoints(path0));
    assert_eq!(33, traverse_waypoints(path1));
    assert_eq!(55, traverse_waypoints(path2));
    assert_eq!(103, traverse_waypoints(path3));
}

#[test]
fn test_input() {
    let path = sort_waypoints(
        parse_waypoints(
            fs::read_to_string("input.txt").expect("Failed to access file.")
        )
    );

    assert_eq!(6013, traverse_waypoints(path));
}
