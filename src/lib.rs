// The values of the enum are used to sort the input path. To maximize the distances traversed
// (see README.md), the beginning node must have the hightest value. Because R is the beginning,
// it is assigned the highest value.
#[derive(Eq, Ord, Clone, PartialOrd, PartialEq, Debug)]
pub enum Nodes { R = 5, O = 0, Y = 1, G = 2, B = 3, V = 4 }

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

pub fn sort_waypoints(mut path: Vec<Nodes>) -> Vec<Nodes> {
    path.sort_by(|a, b| b.cmp(a));
    path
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
