use std::collections::{HashMap, HashSet};

use aoc2026::input::read_lines;
use components::Component;

pub mod components;

fn can_go(coord: (i64, i64), delta: (i64, i64), board: &HashMap<(i64, i64), Component>, max_r: i64, max_c: i64) -> i64 {
    if coord.0 + delta.0 < 0 || coord.0 + delta.0 >= max_r || coord.1 + delta.1 < 0 || coord.1 + delta.1 >= max_c {
        return -1
    }
    match board.get(&(coord.0+delta.0, coord.1+delta.1)) {
        Some(c) => {c.can_connect(delta)}
        None => {0}
    }
}

fn fill_by_rules(board: &mut HashMap<(i64, i64), Component>, max_r: i64, max_c: i64) -> bool {
    let mut updated = false;
    // Down, right, up, left
    let deltas = vec![(1, 0), (0, 1), (-1, 0), (0, -1)];
    for r in 0..max_r {
        for c in 0..max_c {
            if board.contains_key(&(r,c)) {
                continue;
            }
            let neighbs: Vec<i64> = deltas.iter().map(|d| {
                can_go((r,c), (d.0 as i64, d.1 as i64), board, max_r, max_c)
            }).collect();
            if neighbs.iter().filter(|a| **a < 0).count() == 2 {
                let dirs: Vec<usize> = neighbs.iter().enumerate().map(|(i, d)| {if *d < 0 {i} else {4} }).filter(|s| *s != 4).collect();
                board.insert((r, c), Component::from_obstructions((dirs[0], dirs[1])));
                updated = true;
                continue
            }
            if neighbs.iter().filter(|a| **a > 0).count() == 2 {
                let dirs: Vec<usize> = neighbs.iter().enumerate().map(|(i, d)| {if *d > 0 {i} else {4} }).filter(|s| *s != 4).collect();
                board.insert((r, c), Component::from_connections((dirs[0], dirs[1])));
                updated = true;
            }
        }
    }
    return updated
}

fn print_board(board: &HashMap<(i64, i64), Component>, max_r: i64, max_c: i64) {
    for r in 0..max_r {
        for c in 0..max_c {
            match board.get(&(r, c)) {
                Some(v) => {print!("{}", v.to_string())}
                None => {print!(".")}
            }
        }
        println!("");
    }
}

fn main() {
    let lines = read_lines::<String>("src/input/day9/input.txt").unwrap();
//     let lines: Vec<String> = "..........
// .|.F..|...
// ..|....-..
// ...L.F-..J
// L...#...-.
// .....-...|
// ..7#L..|..
// |.........
// ..||..-.-.
// ..........".split("\n").map(|s| s.to_string()).collect();

    let mut board: HashMap<(i64, i64), Component> = HashMap::new();
    let (max_r, max_c) = (lines.len() as i64, lines[0].len() as i64);
    for (r, line) in lines.iter().enumerate() {
        for (c, val) in line.chars().enumerate() {
            if val == '.' {
                continue;
            }
            board.insert((r as i64, c as i64), val.to_string().parse().unwrap());
        }
    }

    while fill_by_rules(&mut board, max_r, max_c) {}

    print_board(&board, max_r, max_c);
    println!("Day 9, part 1: {}", board.iter().map(|(pos, part)| part.print_time(pos)).sum::<i64>());

    print_board(&board, max_r, max_c);
    println!("Day 9, part 2: {}", board.iter().map(|(pos, part)| part.print_time(pos)).sum::<i64>());
}