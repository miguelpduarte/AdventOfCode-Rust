#![feature(test)]
extern crate test;

use std::collections::HashMap;

fn solve_day(input: String) -> (usize, usize) {
    // Lmao the min stuff is a red herring, what a bait.
    // You can actually just take the different of the totals of each list, as the order does not
    // matter.
    // Actually this seems to work for the example but not for the actual problem. Look into this
    // some other time tho, gtg sleep now.
    let mut left_total: u64 = 0;
    let mut right_total: u64 = 0;
    let mut left_occurrences: HashMap<u64, u64> = HashMap::new();
    let mut right_occurrences: HashMap<u64, u64> = HashMap::new();

    for line in input.lines() {
        let (left, right) = line
            .split_once("   ")
            .expect("Exactly 3 spaces between numbers");
        let left = left.parse::<u64>().expect("is number");
        let right = right.parse::<u64>().expect("is number");

        left_total += left;
        right_total += right;

        *left_occurrences.entry(left).or_default() += 1;
        *right_occurrences.entry(right).or_default() += 1;
    }

    let p1 = left_total.abs_diff(right_total);

    let p2: u64 = left_occurrences
        .into_iter()
        .map(|(left_num, left_num_count)| {
            // Calc "value" of line - similarity score increase
            // The value of each line would be the left number's value times the number of times it
            // appears on the right list.
            // Since we already counted how many times the left number shows up on the left as well, we
            // can roll up both by doing: left num val * left num occurrences * left num occurrences in
            // right list
            let count_in_right = right_occurrences
                .get(&left_num)
                .copied()
                .unwrap_or_default();
            left_num * left_num_count * count_in_right
        })
        .sum();

    (
        p1.try_into().expect("conversion error"),
        p2.try_into().expect("u64 > usize"),
    )
}

#[test]
fn example_input() {
    let input = "3   4
4   3
2   5
1   3
3   9
3   3"
        .to_owned();
    let res = solve_day(input);
    assert_eq!(res.0, 11);
    assert_eq!(res.1, 31);
}

#[test]
fn prod_solution() {
    use std::fs::read_to_string;

    let input = read_to_string(format!("inputs/{}", "1.in")).unwrap();
    let res = solve_day(input);
    assert_eq!(res.0, 2113135);
    assert_eq!(res.1, 19097157);
}

aoc2024::day_main!("1.in");
