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

fn get_insert_index(cost: i32, queue: &Vec<(i32, i32, Vec<(i32, i32)>)>) -> usize {
    for i in 0..queue.len() {
        if cost > queue[i].0 {
            return i
        }
    }
    return queue.len()
}

fn bfs(start: &(i32,i32), map: &HashMap<(i32, i32), i32>, dists: &mut HashMap<(i32, i32), i32>) {
    let mut queue: Vec<(usize, (i32, i32))> = Vec::new();
    queue.push((0, *start));
    while !queue.is_empty() {
        let (steps, pos) = queue.pop().unwrap();
        if dists.contains_key(&pos) {
            continue;
        }
        dists.insert(pos, steps as i32);
        for (dr, dc) in [(1,0), (-1,0), (0,1), (0,-1)].into_iter() {
            let new_pos = (pos.0+dr, pos.1+dc);
            if dists.contains_key(&new_pos) || map.contains_key(&new_pos) && map.get(&new_pos).unwrap() == &1 {
                continue;
            }
            queue.insert(0, (steps+1, new_pos))
        }
    }
}

fn steer_all_robots(map: &HashMap<(i32, i32), i32>) -> i32 {
    let robot_start: Vec<(i32, i32)> = map.iter().filter(|s| *s.1 == 2).map(|s| *s.0).collect();
    let shelters: Vec<(i32, i32)> = robot_start.iter().map(|robot| {
        let (_, p) = find_shelter(robot, map);
        p
    }).collect();
    let mut dists: HashMap<(i32, i32), i32> = HashMap::new();
    for shelter in shelters.iter() {
        bfs(shelter, map, &mut dists);
    }
    let mut queue: Vec<(i32, i32, Vec<(i32, i32)>)> = Vec::new();
    let mut visited: HashSet<Vec<(i32, i32)>> = HashSet::new();
    queue.push((0, 0, robot_start.clone()));
    while !queue.is_empty() {
        let (_, steps, robots) = queue.pop().unwrap();
        if robots.iter().all(|r| shelters.contains(r)) {
            return steps
        }
        if visited.contains(&robots) {
            continue;
        }
        visited.insert(robots.clone());

        for (dr, dc) in [(1,0), (-1,0), (0,1), (0,-1)].into_iter() {
            let mut new_robots: Vec<(i32, i32)> = robots.clone();
            for (i, robot) in robots.iter().enumerate() {
                let new_pos = (robot.0+dr, robot.1+dc);
                match map.get(&new_pos) {
                    Some(v) => {if *v != 1 {new_robots[i] = new_pos} else {new_robots[i] = *robot}}
                    None => {new_robots[i] = new_pos}
                }
            }
            if visited.contains(&new_robots) {
                continue
            }
            let cost = steps + 1 + new_robots.iter().map(|p| dists.get(p).unwrap()).max().unwrap();
            queue.insert(get_insert_index(cost, &queue), (cost, steps+1, new_robots));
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