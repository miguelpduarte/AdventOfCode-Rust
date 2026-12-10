#![feature(test)]
#![feature(int_roundings)]

extern crate test;

const DIAL_SIZE: isize = 100;

fn resolve_day(input: &str) -> (usize, usize) {
    let mut dial: isize = 50;
    let mut zero_count = 0;
    let mut extra_zero_count = 0;
    for line in input.lines() {
        let (direction, amount) = line.split_at(1);
        let amount = amount.parse::<isize>().unwrap();
        let modifier: isize = match direction {
            "L" => -1,
            "R" => 1,
            _ => unreachable!(),
        };
        dbg!(dial, amount * modifier);
        let extra_turns = dial.turn_dial(amount * modifier);
        extra_zero_count += extra_turns;
        dbg!(extra_turns);

        if dial == 0 {
            zero_count += 1;
        }
    }

    (zero_count, extra_zero_count)
}

trait DialTurner {
    fn turn_dial(&mut self, movement: isize) -> usize;
}

impl DialTurner for isize {
    fn turn_dial(&mut self, movement: isize) -> usize {
        // E.g. R1000 would be just rotating 10 times and staying in the same place.
        // So, extra_loops would be 10 and simplified would be 0, as expected.
        let movement_extra_loops = movement.div_euclid(DIAL_SIZE).unsigned_abs();

        let movement_simplified = movement.rem_euclid(DIAL_SIZE);

        // This is never negative because movement_simplified comes from rem_euclid which is always
        // >= 0 and mapped to our modular space.
        let new_dial = self.wrapping_add(movement_simplified);
        let whole_turns = new_dial.div_euclid(DIAL_SIZE).unsigned_abs();

        *self = new_dial.rem_euclid(DIAL_SIZE);

        movement_extra_loops + whole_turns
    }
}

#[cfg(test)]
mod spot_tests {
    use super::*;

    #[test]
    fn test_rotation() {
        let mut dial: isize = 11;
        // R8
        dial.turn_dial(8);
        assert_eq!(dial, 19);
        // L19
        dial.turn_dial(-19);
        assert_eq!(dial, 0);

        let mut dial: isize = 5;
        // L10
        dial.turn_dial(-10);
        assert_eq!(dial, 95);
        // R5
        dial.turn_dial(5);
        assert_eq!(dial, 0);
    }

    #[test]
    fn test_overflow_lol() {
        let mut dial = 90;
        // R15
        dial.turn_dial(15);
        assert_eq!(dial, 5);

        let mut dial = 89;
        // R48
        dial.turn_dial(48);
        assert_eq!(dial, 37);
    }

    #[test]
    /// Starting at 0 shouldn't count as an "extra 0"
    /// (taken from example input step 5)
    fn test_edge_case_starting_at_0() {
        let mut dial = 0;
        // L5
        let extra = dial.turn_dial(-5);
        assert_eq!(dial, 95);
        assert_eq!(extra, 0);
    }
}

// p2: 6556 too high
aoc2025::do_day!(resolve_day, 1120);
aoc2025::day_example_input!(
    resolve_day,
    r"L68
L30
R48
L5
R60
L55
L1
L99
R14
L82",
    3,
    6
);
