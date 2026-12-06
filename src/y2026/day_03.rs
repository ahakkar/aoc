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
#![allow(clippy::needless_return)]
#![allow(clippy::needless_range_loop)]
#![allow(clippy::only_used_in_recursion)]
#![allow(clippy::never_loop)]
#![allow(clippy::useless_vec)]
#![allow(clippy::collapsible_if)]

use std::{collections::HashSet, hash::Hash};

use crate::{
    Fro, Solution, TaskResult,
    util::{direction::Direction, grid::XyGrid, point2::Point2},
};
use grid::Grid;
use num_integer::sqrt;

// Can add more shared vars here
pub struct FoggyForest {
    map: Grid<char>,
}

// Can be used to implement fancier task-specific parsing
impl Fro for FoggyForest {
    fn fro(input: &str) -> Self {
        let data: Vec<char> = input.replace("\n", "").chars().collect();
        Self {
            map: Grid::from_vec(
                input.replace("\n", "").chars().collect(),
                sqrt(data.len()),
            ),
        }
    }
}

// Main solvers
impl Solution for FoggyForest {
    fn silver(&self) -> TaskResult {
        let mut edges: HashSet<(Point2, Point2)> = HashSet::new();

        // Find edges
        for y in 0..self.map.rows() {
            for x in 0..self.map.cols() {
                if self.map.get(y, x) == Some(&'#') {
                    let start = Point2::new(x as i64, y as i64);

                    for dir in [Direction::East, Direction::South] {
                        self.recurse(&mut start.step(dir), start, &mut edges, dir);
                    }
                }
            }
        }

        let squares = edges
            .iter()
            // Loop over horizontal edges only
            .filter(|(a, b)| a.y == b.y)
            // Check if the 3 other edges exist
            .filter(|edge| {
                let (a, b) = **edge;
                let down = Point2::new(0, b.x - a.x);

                edges.contains(&(a + down, b + down))
                    && edges.contains(&(a, a + down))
                    && edges.contains(&(b, b + down))
            })
            .count();

        TaskResult::Usize(squares)
    }

    fn gold(&self) -> TaskResult {
        let mut points: HashSet<Point2> = HashSet::new();
        let mut sum = 0;

        // Find points
        let mut points = Vec::new();
        for y in 0..self.map.rows() {
            for x in 0..self.map.cols() {
                let p = Point2::new(x as i64, y as i64);
                if self.map.get_point(p) == Some(&'#') {
                    points.push(p);
                }
            }
        }

        // Test every point pair as one edge of a possible square
        for (i, &a) in points.iter().enumerate() {
            for &b in &points[i + 1..] {
                let dx = b.x - a.x;
                let dy = b.y - a.y; // always >= 0 here

                // Keep only one edge direction per square
                if dy == 0 || dx < 0 {
                    continue;
                }

                let v = Point2::new(-dy, dx);

                if self.map.is_point(a + v, '#') && self.map.is_point(b + v, '#') {
                    sum += 1;
                }
            }
        }

        TaskResult::Usize(sum)
    }
}

// For assisting functions
impl FoggyForest {
    fn recurse(
        &self,
        next: &mut Point2,
        start: Point2,
        edges: &mut HashSet<(Point2, Point2)>,
        dir: Direction,
    ) {
        let res = self.map.get_point(*next);

        // Out of bounds
        if res.is_none() {
            return;
        }
        // Found 1 edge
        if res == Some(&'#') {
            edges.insert((start, *next));
        }
        // Continue search
        next.step_mut(dir);
        self.recurse(next, start, edges, dir);
    }
}

// cargo test --lib y2026::day_XX
// cargo test --lib day_XX
#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::utils::read_data_from_file;

    #[test]
    fn test() {
        let test_data = read_data_from_file("input/2026/test/03.txt");
        let queue = FoggyForest::fro(&test_data);

        assert_eq!(queue.silver(), TaskResult::Usize(1));
        assert_eq!(queue.gold(), TaskResult::Usize(402));
    }

    #[test]
    fn real() {
        let real_data = read_data_from_file("input/2026/real/03.txt");
        let queue = FoggyForest::fro(&real_data);

        assert_eq!(queue.silver(), TaskResult::Usize(6));
        assert_eq!(queue.gold(), TaskResult::Usize(1929));
    }
}
