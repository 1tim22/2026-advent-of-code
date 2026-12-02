#![allow(dead_code)]
use std::iter;

#[derive(Clone, PartialEq, Debug)]
pub enum Nodes { R, O, Y, G, B, V }

// Define the order of the waypoints
const MAP: [Nodes; 6] = [Nodes::R, Nodes::O, Nodes::Y, Nodes::G, Nodes::B, Nodes::V];

pub fn traverse_waypoints(path: Vec<Nodes>) -> usize {
    // Beginning at Nodes::R, proceed to next item in path, counting the distance
    let mut current: Nodes = Nodes::R;

    let distances = path.iter().map(|waypoint| {
        let next     = MAP.into_iter().position(|x| *waypoint == x).expect("Could compare colors");
        let position = MAP.into_iter().position(|x|   current == x).expect("Could compare colors");

        current = waypoint.clone();

        // DEBUG
        println!("waypoint | next | position");
        println!("       {:?} |             {:?} |             {:?}", waypoint, next, position);

        // Calculate the distance to the next waypoint
        if next <= position {
            MAP.len() - (position - next)
        } else {
            next - position
        }
    });

    distances.sum()
}

pub fn parse_waypoints(contents: String) -> Vec<Nodes> {
    contents.trim_end().chars()
        .map(|c| match c {
            'r' => Nodes::R,
            'o' => Nodes::O,
            'y' => Nodes::Y,
            'g' => Nodes::G,
            'b' => Nodes::B,
            'v' => Nodes::V,

            _   => panic!("Undefined waypoint found!")
        }).collect::<Vec<Nodes>>()
}
