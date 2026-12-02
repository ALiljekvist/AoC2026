use std::fs::read_to_string;

fn travel_to_next(start: &mut usize, next: &char, order: &Vec<char>) -> usize {
    let mut dist = 1;
    while order[(*start + dist) % order.len()] != *next {
        dist += 1
    }
    *start = (*start + dist) % order.len();
    return dist
}

fn go_the_distance(program: &Vec<char>, order: &Vec<char>) -> usize {
    let mut pos = 0;
    let mut dist = 0;
    for next_waypoint in program.iter() {
        dist += travel_to_next(&mut pos, next_waypoint, order);
    }
    return dist
}

fn go_the_long_distance(program: &Vec<(char, usize)>, order: &Vec<char>) -> usize {
    let mut pos = 0;
    let mut dist = 0;
    for (next_waypoint, count) in program.iter() {
        dist += travel_to_next(&mut pos, next_waypoint, order);
        dist += 6*(count-1);
    }
    return dist
}

fn rearrange(instruction_set: Vec<char>, order: &Vec<char>) -> Vec<(char, usize)> {
    let mut _new_instructions: Vec<(char, usize)> = Vec::new();
    // Starting on red, it is always best to use all of those to start, then the furthest from red
    // which is violet, and then blue, and so on...
    let counts: Vec<usize> = order.iter().map(|c| instruction_set.iter().filter(|x| *x == c).count()).collect();
    if counts[0] > 0 {
        _new_instructions.push(('r', counts[0]));
    }
    for i in (1..order.len()).into_iter().rev() {
        if counts[i] == 0 {
            continue
        }
        _new_instructions.push((order[i], counts[i]));
    }
    return _new_instructions;
}

fn main() {
    let program: Vec<char> = read_to_string("src/input/day2/input.txt").unwrap().replace("\n", "").chars().collect();
    let order: Vec<char> = "roygbv".chars().collect();
    println!("Day 2, part 1: {}", go_the_distance(&program, &order));
    let new_program = rearrange(program, &order);
    println!("Day 2, part 2: {}", go_the_long_distance(&new_program, &order));
}