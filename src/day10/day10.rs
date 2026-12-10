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
    return robots.iter().map(|r| {
        let (d, _) = find_shelter(r, map);
        d
    }).sum()
}

fn find_shelter(robot: &(i32, i32), map: &HashMap<(i32, i32), i32>) -> (i32, (i32, i32)) {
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
                    return (steps, pos)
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
            queue.insert(0, (steps+1, new_pos));
        }
    }
    return (-1, (0, 0))
}

fn steer_all_robots(map: &HashMap<(i32, i32), i32>) -> i32 {
    let robot_start: Vec<(i32, i32)> = map.iter().filter(|s| *s.1 == 2).map(|s| *s.0).collect();
    let shelters: Vec<(i32, i32)> = robot_start.iter().map(|robot| {
        let (_, p) = find_shelter(robot, map);
        p
    }).collect();
    let mut queue: Vec<(i32, Vec<(i32, i32)>)> = Vec::new();
    let mut visited: HashSet<Vec<(i32, i32)>> = HashSet::new();
    let mut min_dist: i32 = robot_start.iter().enumerate().map(|(i, r)| {
        let s = shelters[i];
        (r.0-s.0).abs() + (r.1-s.1).abs()
    } ).sum();
    queue.push((0, robot_start.clone()));
    while !queue.is_empty() {
        let (steps, robots) = queue.pop().unwrap();
        if robots.iter().all(|r| shelters.contains(r)) {
            println!("Steps for {} robots: {}", robot_start.len(), steps);
            return steps
        }
        if visited.contains(&robots) {
            continue;
        }
        let dist = robots.iter().enumerate().map(|(i, r)| {
        let s = shelters[i];
        (r.0-s.0).abs() + (r.1-s.1).abs()
    } ).sum();
        if robots.len() > 3 && dist > min_dist + 30 - robots.len() as i32 / 2 {
            continue;
        }
        visited.insert(robots.clone());
        if dist < min_dist {
            min_dist = dist;
        }
        for (dr, dc) in [(1,0), (-1,0), (0,1), (0,-1)].iter() {
            let mut new_robots: Vec<(i32, i32)> = Vec::new();
            for robot in robots.iter() {
                let new_pos = (robot.0+dr, robot.1+dc);
                match map.get(&new_pos) {
                    Some(v) => {if *v == 1 {new_robots.push(robot.to_owned())} else {new_robots.push(new_pos)}}
                    None => {new_robots.push(new_pos)}
                }
            }
            if visited.contains(&new_robots) {
                continue
            }
            queue.insert(0, (steps+1, new_robots));
        }
    }
    return -1
}

fn main () {
    let inp: Vec<String> = read_to_string("src/input/day10/input.txt").unwrap().split("\n\n").map(|s| s.to_string()).collect();
    let maps: Vec<HashMap<(i32, i32), i32>> = inp.iter().map(|s| parse_map(s.clone())).collect();
    let mut total: i64 = 1;
    for map in maps.iter() {
        total *= steer_each_robot(&map) as i64;
    }
    println!("Day 10, part 1: {}", total);
    total = 1;
    for map in maps {
        total *= steer_all_robots(&map) as i64;
    }
    println!("Day 10, part 2: {}", total);
}