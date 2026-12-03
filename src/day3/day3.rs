use aoc2026::input::read_lines;
use std::{collections::HashSet};

fn count_squares(forest: &HashSet<(i32, i32)>, count_diagonal: bool) -> i32 {
    let mut square_count = 0;
    let mut trees: Vec<&(i32, i32)> = forest.iter().collect();
    // Sort to make sure the are ordered by column
    trees.sort_unstable_by_key(|a| (a.1, a.0));
    for i in 0..trees.len() {
            for j in i+1..trees.len() {
                if trees[j].0 <= trees[i].0 {
                    // Only count in one direction.
                    continue;
                }
                let dx = trees[j].0 - trees[i].0;
                let dy = trees[j].1 - trees[i].1;
                if dy > 0 && !count_diagonal {
                    // Skip if we do not count diagonal squares.
                    continue
                }
                if forest.contains(&(trees[i].0-dy, trees[i].1+dx)) && forest.contains(&(trees[j].0-dy, trees[j].1+dx)) {
                    square_count += 1;
                }
            }
        }
    return square_count
}

fn main() {
    let lines = read_lines::<String>("src/input/day3/input.txt").unwrap();
    let mut forest: HashSet<(i32, i32)> = HashSet::new();
    for y in 0..lines.len() {
        for (x, mark) in lines[y].chars().enumerate() {
            if mark == '#' {
                forest.insert((x as i32, y as i32));
            }
        }
    }
    
    println!("Day 3, part 1: {}", count_squares(&forest, false));
    println!("Day 3, part 1: {}", count_squares(&forest, true));
}