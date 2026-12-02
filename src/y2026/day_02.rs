/*
 * 2026 Advent of Code with Rust
 * Author: Antti Hakkarainen
 * https://github.com/ahakkar/
 **/

#![allow(dead_code)]
#![allow(unused_parens)]
#![allow(unused_imports)]
#![allow(unused_variables)]
#![allow(unused_mut)]
#![allow(unused_assignments)]
#![allow(unused_must_use)]
#![allow(clippy::needless_return)]
#![allow(clippy::needless_range_loop)]
#![allow(clippy::only_used_in_recursion)]
#![allow(clippy::never_loop)]
#![allow(clippy::useless_vec)]
#![allow(clippy::collapsible_if)]
#![allow(clippy::explicit_counter_loop)]

use std::{collections::HashMap, hash::Hash};

use crate::{Fro, Solution, TaskResult};

// Can add more shared vars here
pub struct FulminatingFarmland {
    data: Vec<char>,
    first: HashMap<char, i32>,
}

// Can be used to implement fancier task-specific parsing
impl Fro for FulminatingFarmland {
    fn fro(input: &str) -> Self {
        Self {
            data: input.chars().collect(),
            first: HashMap::from([
                ('r', 0),
                ('o', 1),
                ('y', 2),
                ('g', 3),
                ('b', 4),
                ('v', 5),
            ]),
        }
    }
}

// Main solvers
impl Solution for FulminatingFarmland {
    fn silver(&self) -> TaskResult {
        let mut prev = 0;
        let mut dist = 0;

        for char in &self.data {
            let pos = self.first.get(char).unwrap();

            let mut diff = (pos - prev).rem_euclid(6);
            if diff == 0 {
                diff = 6;
            }

            dist += diff;
            prev = *pos;
        }

        TaskResult::I32(dist)
    }

    fn gold(&self) -> TaskResult {
        let mut total_moves = 0;
        let mut traveled_distance = 0;
        let mut current: char = 'r'; // Repeating string starts from r

        // Count occurencies
        let mut counts: HashMap<char, i32> =
            HashMap::from([('r', 0), ('o', 0), ('y', 0), ('g', 0), ('b', 0), ('v', 0)]);

        for char in &self.data {
            *counts.get_mut(char).unwrap() += 1;
            total_moves += 1;
        }

        while total_moves > 0 {
            let current_position = self.first.get(&current).unwrap();

            // try the longest move first
            for candidate_distance in (1..=6).rev() {
                let target = (current_position + candidate_distance) % 6;
                let next = &self.first.iter().find(|(_, v)| **v == target).unwrap().0;
                let mut chars_left = counts.get_mut(next).unwrap();

                if *chars_left > 0 {
                    *chars_left -= 1;
                    traveled_distance += candidate_distance;
                    current = **next;
                    break;
                }
            }
            total_moves -= 1;
        }

        println!("{:?}, total: {}", counts, total_moves);
        TaskResult::I32(traveled_distance)
    }
}

// For assisting functions
impl FulminatingFarmland {}

// cargo test --lib y2026::day_XX
// cargo test --lib day_XX
#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::utils::read_data_from_file;

    #[test]
    fn test() {
        let test_data = read_data_from_file("input/2026/test/02.txt");
        let queue = FulminatingFarmland::fro(&test_data);

        assert_eq!(queue.silver(), TaskResult::Usize(16));
        assert_eq!(queue.gold(), TaskResult::Usize(0));
    }

    #[test]
    fn real() {
        let real_data = read_data_from_file("input/2026/real/02.txt");
        let queue = FulminatingFarmland::fro(&real_data);

        assert_eq!(queue.silver(), TaskResult::Usize(3559));
        assert_eq!(queue.gold(), TaskResult::Usize(0));
    }
}
