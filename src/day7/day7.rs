use aoc2026::input::read_lines;
use std::collections::HashMap;

fn find_location(target: &str, instructions: &Vec<String>, memory: &mut HashMap<String, (i32, i32)>) -> (i32, i32) {
    let instruction_set: Vec<&String> = instructions.iter().filter(|s| s.starts_with(&format!("{} ", target))).collect();
    let instruction = instruction_set[0];
    let desc = instruction.strip_prefix(&format!("{} is ", target)).unwrap();
    if desc.starts_with("at") {
        let vals: Vec<i32> = desc.replace("at ", "").split(",").into_iter().map(|a| a.parse().unwrap()).collect();
        let loc = (vals[0], vals[1]); 
        memory.insert(target.to_string(), loc);
        return loc
    } else if desc.starts_with("between") {
        let vals: Vec<String> = desc.replace("between ", "").split(" and ").into_iter().map(|s| s.to_string()).collect();
        let l1 = find_location(&vals[0], instructions, memory);
        let l2 = find_location(&vals[1], instructions, memory);
        let loc = ((l1.0+l2.0)/2, (l1.1+l2.1)/2);
        memory.insert(target.to_string(), loc);
        return loc
    }
    // else it is descibed relative to another target
    let parts: Vec<&str> = desc.split(" from ").into_iter().collect();
    let l1 = find_location(parts[1], instructions, memory);
    let l2: Vec<i32> = parts[0].split(",").into_iter().map(|a| a.parse().unwrap()).collect();
    let loc = (l1.0 + l2[0], l1.1 + l2[1]);
    memory.insert(target.to_string(), loc);
    return loc
}

fn find_x(instructions: &Vec<String>, memory: &mut HashMap<String, (i32, i32)>) -> (i32, i32) {
    // Remove the rules that have already been solved
    let mut instructions_left: Vec<String> = instructions.iter().filter(|s| !memory.contains_key(s.split(" ").next().unwrap())).map(|s| s.clone()).collect();
    while !memory.contains_key("X") {
        println!("{}", instructions_left.len());
        let mut to_remove: Vec<usize> = Vec::new();
        for (i, instruction) in instructions_left.iter().enumerate() {
            if try_solve(instruction, memory) {
                to_remove.push(i);
            }
        }
        // keep removing the rules that have already been solved
        for index in to_remove.into_iter().rev() {
            instructions_left.remove(index);
        }
    }
    return *memory.get("X").unwrap()
}

fn try_solve(instruction: &String, memory: &mut HashMap<String, (i32, i32)>) -> bool {
    if instruction.contains("between") {
        let vars: Vec<String> = instruction.replace(" is between ", " ").replace(" and ", " ").split(" ").into_iter().map(|s| s.to_string()).collect();
        // Check if X is between the other two, do as before
        let vals: Vec<Option<&(i32, i32)>> = vars.iter().map(|v| memory.get(v)).collect();
        if vals.iter().filter(|o| **o == None).count() > 1 {
            // Too many unknowns to solve right now
            return false
        }
        // Straight forward
        if vals[0] == None {
            // let l1 = find_x(&vals[1], instructions);
            // let l2 = find_x(&vals[2], instructions);
            let l1 = vals[1].unwrap();
            let l2 = vals[2].unwrap();
            memory.insert(vars[0].clone(), ((l1.0+l2.0)/2, (l1.1+l2.1)/2));
            return true
            // return Some(((l1.0+l2.0)/2, (l1.1+l2.1)/2))
        }
        // X is one of the other measurements, meaning it is double the distance away from the delta of the other two
        let l1 = vals[0].unwrap();
        let target: String;
        let l2 = if vals[1] != None {
            target = vars[1].clone();
            &vals[1].unwrap()
        } else {
            target = vars[2].clone();
            &vals[2].unwrap()
        };
        memory.insert(target, (2*l1.0 - l2.0, 2*l1.1 - l2.1));
        return true
    // X is given in relation to one other point
    } else if instruction.contains("from") {
        let vars: Vec<String> = instruction.replace(" is ", " ").replace(" from ", " ").split(" ").into_iter().map(|s| s.to_string()).collect();
        let val0 = memory.get(&vars[0]);
        let val2 = memory.get(&vars[2]);
        let l2: Vec<i32> = vars[1].split(",").into_iter().map(|a| a.parse().unwrap()).collect();
        if val0 == None {
            if val2 == None {
                return false
            }
            // Same as part 1
            let l1 = val2.unwrap();
            memory.insert(vars[0].clone(), (l1.0 + l2[0], l1.1 + l2[1]));
            return true
        }
        // X is the base, so add the negative delta
        let l1 = val0.unwrap();
        memory.insert(vars[2].clone(), (l1.0 - l2[0], l1.1 - l2[1]));
        return true
    }
    // Position is given, just parse
    let parts: Vec<&str> = instruction.split(" is at ").collect();
    let vals: Vec<i32> = parts[1].split(",").into_iter().map(|a| a.parse().unwrap()).collect();
    let target = instruction.split(" ").next().unwrap().to_string();
    memory.insert(target, (vals[0], vals[1]));
    return true
}

fn main() {
    let instructions = read_lines::<String>("src/input/day7/input.txt").unwrap();
    // let (instructions, x_instruction) = parse_instructions(&lines);

    let mut memory = HashMap::new();
    let mut location =  find_location("SHOVEL", &instructions, &mut memory);
    println!("Day 7, part 1: {},{}", location.0, location.1);

    // println!("{:?}", memory);
    location = find_x(&instructions, &mut memory);
    println!("Day 7, part 2: {},{}", location.0, location.1);
}