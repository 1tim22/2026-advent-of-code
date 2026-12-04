#[derive(Eq, Ord, Clone, Copy, PartialOrd, PartialEq, Debug)]
pub enum Forest { Ground, Tree }

pub fn count_squares(map: Vec<Vec<Forest>>) -> usize {
    map.clone().into_iter().enumerate().map(|(x, row)| {
        let trees = row.into_iter().enumerate().filter(|(_, value)| &Forest::Tree == value);

        // Each tree must be examined to see if it is part of a box (scanning to the right and down)
        trees.clone().map(|(y, _)| {
            trees.clone().map(|(y_, _)| {
                // Process the next point
                if y_ > y {
                    // This is the distance between two horizontal trees
                    // Because we are testing for squares, this distance applies virtically too
                    let delta = y_ - y;

                    // We already know that (x, y) and (x, y_) are trees
                    // Ignore imaginary squares (calculated points out-of-bounds)
                    let test =  map.len() > (x + delta)
                        // Test the two bottom cornners
                        && Forest::Tree == map[x + delta][y]
                        && Forest::Tree == map[x + delta][y_];

                    if test { 1 } else { 0 }
                } else {
                    0
                }
            }).collect::<Vec<usize>>()
        }).flatten().sum::<usize>()
    }).collect::<Vec<usize>>().into_iter().sum::<usize>()
}

pub fn parse_map(contents: String) -> Vec<Vec<Forest>> {
    contents.split_whitespace().map(|line| line
        .chars()
        .map(|c| match c {
            '#' => Forest::Tree,
            _   => Forest::Ground
        }).collect::<Vec<Forest>>()
    ).collect::<Vec<Vec<Forest>>>()
}
