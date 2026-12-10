#![feature(test)]
extern crate test;

fn solve_day(input: String) -> (usize, usize) {
    let p1 = 0;

    let p2 = 0;

    (p1, p2)
}

#[test]
fn example_input() {
    let input = "".to_owned();
    let res = solve_day(input);
    assert_eq!(res.0, 0);
    // assert_eq!(res.1, 81);
}

#[test]
fn prod_solution() {
    use std::fs::read_to_string;

    let input = read_to_string(format!("inputs/{}", "changeme.in")).unwrap();
    let res = solve_day(input);
    assert_eq!(res.0, 42);
    assert_eq!(res.1, 42);
}

aoc2024::day_main!("changeme.in");
