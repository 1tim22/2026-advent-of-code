use ordermap::OrderMap;

pub fn parse_input(contents: String) -> OrderMap<u32,u32> {
    // Parse the raw contents into u32
    let list = contents.split_whitespace()
        .map(|row| row.parse::<u32>().expect("Could not parse input to u32."));

    let mut pairs = OrderMap::new();

    // Using a map, count the number of occurrences of each number
    for num in list {
        *pairs.entry(num).or_insert(0) += 1;
    }

    // Sort by the value (number of occurrences of each number)
    pairs.sort_by(|_, c0, _, c1| c0.cmp(c1));

    pairs
}
