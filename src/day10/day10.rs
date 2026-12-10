use std::cmp::Reverse;
use std::fs::read_to_string;
use std::collections::{HashMap, HashSet};

fn parse_map(section: String) -> HashMap<(i32, i32), i32> {
    let mut map: HashMap<(i32, i32), i32> = HashMap::new();
    for (r, row) in section.split("\n").filter(|s| !s.is_empty()).into_iter().enumerate() {
        for (c, ch) in row.chars().enumerate() {
            match ch {
                '#' => {map.insert((r as i32, c as i32), 1);}
                '@' => {map.insert((r as i32, c as i32), 2);}
                'S' => {map.insert((r as i32, c as i32), 3);}
                _ => {}
            }
        }
    }
    return map
}

fn steer_each_robot(map: &HashMap<(i32, i32), i32>) -> i32 {
    let robots: Vec<(i32, i32)> = map.iter().filter(|s| *s.1 == 2).map(|s| *s.0).collect();
    return robots.iter().map(|r| find_shelter(r, map)).sum()
}

fn find_shelter(robot: &(i32, i32), map: &HashMap<(i32, i32), i32>) -> i32 {
    let mut queue: Vec<(i32, (i32, i32))> = Vec::new();
    let mut visited: HashSet<(i32, i32)> = HashSet::new();
    queue.push((0, *robot));
    while !queue.is_empty() {
        let (steps, pos) = queue.pop().unwrap();
        if visited.contains(&pos) {
            continue;
        }
        match map.get(&pos) {
            Some(v) => {
                if *v == 3 {
                    return steps
                }
            }
            None => {}
        }
        visited.insert(pos);
        for (dr, dc) in [(1,0), (-1,0), (0,1), (0,-1)].iter() {
            let new_pos = (pos.0+dr, pos.1+dc);
            if visited.contains(&new_pos) {
                continue;
            }
            match map.get(&new_pos) {
                Some(v) => {
                    if *v == 1 {
                        continue
                    }
                }
                None => {}
            }
            queue.push((steps+1, new_pos));
        }
        queue.sort_by_key(|s| (s.0, Reverse(s.0)));
    }
    return -1
}

fn main () {
    let inp: Vec<String> = read_to_string("src/input/day10/input.txt").unwrap().split("\n\n").map(|s| s.to_string()).collect();
    let maps: Vec<HashMap<(i32, i32), i32>> = inp.iter().map(|s| parse_map(s.clone())).collect();
    let mut total: i64 = 1;
    for map in maps {
        total *= steer_each_robot(&map) as i64;
    }
    println!("Day 10, part 1: {}", total);
}