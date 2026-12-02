// The values of the enum are used to sort the input path. To maximize the distances traversed
// (see README.md), the beginning node must have the hightest value. Because R is the beginning,
// it is assigned the highest value.
#[derive(Eq, Ord, Clone, PartialOrd, PartialEq, Debug)]
pub enum Nodes { R = 5, O = 0, Y = 1, G = 2, B = 3, V = 4 }

pub fn traverse_waypoints(path: Vec<Nodes>) -> usize {
    let mut current = Nodes::R;

    let distances = path.iter().map(|waypoint| {
        let d = distance(&current, waypoint);
        current = waypoint.clone();
        d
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

fn distance(a: &Nodes, b: &Nodes) -> usize {
    let a_ = next(a);

    if &a_ != b {
        return 1 + distance(&a_, b)
    } else {
        1
    }
}

fn next(node: &Nodes) -> Nodes {
    match node {
        Nodes::R => Nodes::O,
        Nodes::O => Nodes::Y,
        Nodes::Y => Nodes::G,
        Nodes::G => Nodes::B,
        Nodes::B => Nodes::V,
        Nodes::V => Nodes::R,
    }
}
