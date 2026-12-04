use day_3::*;

#[test]
fn one_square_0() {
    let map = concat!(
        /*  0 */ "#...#", "\n",
        /*  5 */ ".....", "\n",
        /* 10 */ ".....", "\n",
        /* 15 */ ".....", "\n",
        /* 20 */ "#...#"
    );
    println!("\nmap:\n{map}\n");

    let count = count_squares(
        parse_map(map.to_string())
    );
    println!("count: {:?}", count);

    assert_eq!(1, count);
}

#[test]
fn one_square_1() {
    let map = concat!(
        /*  0 */ ".#..#", "\n",
        /*  5 */ ".....", "\n",
        /* 10 */ ".....", "\n",
        /* 15 */ ".#..#", "\n",
        /* 20 */ "....."
    );
    println!("\nmap:\n{map}\n");

    let count = count_squares(
        parse_map(map.to_string())
    );
    println!("count: {:?}", count);

    assert_eq!(1, count);
}

#[test]
fn one_square_2() {
    let map = concat!(
        /*  0 */ ".....", "\n",
        /*  5 */ ".....", "\n",
        /* 10 */ ".##..", "\n",
        /* 15 */ ".##..", "\n",
        /* 20 */ "....."
    );
    println!("\nmap:\n{map}\n");

    let count = count_squares(
        parse_map(map.to_string())
    );
    println!("count: {:?}", count);

    assert_eq!(1, count);
}

#[test]
fn five_squares() {
    let map = concat!(
        /*  0 */ "#.#.#", "\n",
        /*  5 */ ".....", "\n",
        /* 10 */ "#.#.#", "\n",
        /* 15 */ ".....", "\n",
        /* 20 */ "#.#.#"
    );
    println!("\nmap:\n{map}\n");

    let count = count_squares(
        parse_map(map.to_string())
    );
    println!("count: {:?}", count);

    assert_eq!(5, count);
}
