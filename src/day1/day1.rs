use AoC2026::input::read_lines;
use std::{cmp::Reverse, collections::HashMap};

fn run_day1() {
    let ids = read_lines::<i32>("src/input/day1/input.txt").unwrap();
    println!("Day 1, part 1: {}", find_three_most(&ids, true));
    println!("Day 1, part 2: {}", find_three_most(&ids, false));
}

fn find_three_most(ids: &Vec<i32>, descending: bool) -> i32 {
    // Collect a count for each unique ID
    let mut id_count: HashMap<i32, i32> = HashMap::new();
    for id in ids.iter() {
        let count = id_count.entry(*id).or_insert(0);
        *count += 1;
    }
    // Sort in descending order and keep top 3 counts
    let mut extreme_counts: Vec<(&i32, &i32)> = id_count.iter().collect();
    if descending {
        extreme_counts.sort_by_key(|x| Reverse(x.1));
    } else {
        extreme_counts.sort_by_key(|x| x.1)
    }
    extreme_counts.truncate(3);

    // Return the product of those IDs
    extreme_counts.into_iter().map(|x| x.0).product()
}

fn main() {
    run_day1()
}