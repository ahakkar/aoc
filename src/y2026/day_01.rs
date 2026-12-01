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

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;

use petgraph::data;

use crate::{Fro, Solution, TaskResult};

// Can add more shared vars here
pub struct DustyShed {
    common: HashMap<i32, i32>,
}

impl Fro for DustyShed {
    fn fro(input: &str) -> Self {
        // Split input
        let data: Vec<i32> = input
            .split('\n')
            .map(|line| line.parse::<i32>().unwrap())
            .collect();

        // Count occurencies
        let mut common: HashMap<i32, i32> = HashMap::new();

        for key in data {
            common
                .entry(key)
                .and_modify(|entry| *entry += 1)
                .or_insert(1);
        }

        Self { common }
    }
}

// Main solvers
impl Solution for DustyShed {
    fn silver(&self) -> TaskResult {
        let mut heap = BinaryHeap::new();

        // Sort dict with capped min-heap ordered by value
        for (k, v) in &self.common {
            heap.push(Reverse((v, k)));

            if heap.len() > 3 {
                heap.pop();
            }
        }

        let ans: i32 = heap.into_iter().map(|Reverse((_, k))| k).product();

        TaskResult::Usize(ans.try_into().unwrap())
    }

    fn gold(&self) -> TaskResult {
        let mut heap = BinaryHeap::new();
        let mut ans: i32 = 0;

        // Plain max heap this time, so you get 3 smallest entries
        for (k, v) in &self.common {
            heap.push(Reverse((v, k)));
        }

        if let (
            Some(Reverse((v1, k1))),
            Some(Reverse((v2, k2))),
            Some(Reverse((v3, k3))),
        ) = (heap.pop(), heap.pop(), heap.pop())
        {
            ans = k1 * k2 * k3;
        }

        TaskResult::Usize(ans.try_into().unwrap())
    }
}

// For assisting functions
impl DustyShed {}

// cargo test --lib day_XX
#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::utils::read_data_from_file;

    #[test]
    fn test() {
        let test_data = read_data_from_file("input/2026/test/01.txt");
        let queue = DustyShed::fro(&test_data);

        assert_eq!(queue.silver(), TaskResult::Usize(186276));
        assert_eq!(queue.gold(), TaskResult::Usize(0));
    }

    #[test]
    fn real() {
        let real_data = read_data_from_file("input/2026/real/01.txt");
        let queue = DustyShed::fro(&real_data);

        assert_eq!(queue.silver(), TaskResult::Usize(0));
        assert_eq!(queue.gold(), TaskResult::Usize(0));
    }
}
