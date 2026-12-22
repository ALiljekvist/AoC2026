use aoc2026::input::read_lines;
use std::{collections::HashMap, vec};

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

fn make_equations(instructions: &Vec<String>) -> (HashMap<String, usize>, Vec<Vec<f32>>, Vec<f32>) {
    let mut order = HashMap::new();
    // Create a mapping of all the included items and order
    let mut ind = 0;
    for instruction in instructions.iter() {
        for thing in instruction.split(" ").filter(|s| s.chars().all(|c| c.is_uppercase())) {
            let thing_str = thing.to_string();
            if order.contains_key(&thing_str) {
                // already inserted
                continue;
            }
            order.insert(thing_str, ind);
            ind += 1;
        }
    }
    // Create the system of equations
    let mut a = vec![vec![0.0; order.len()*2]; instructions.len()*2];
    let mut b = vec![0.0; instructions.len()*2];
    for (i, instruction) in instructions.iter().enumerate() {
        if instruction.contains("between") {
            let things: Vec<&str> = instruction.split(" ").filter(|s| s.chars().all(|c| c.is_uppercase())).collect();
            let c1 = order.get(things[0]).unwrap();
            a[2*i][2*c1] = 2.0;
            a[2*i+1][2*c1+1] = 2.0;
            let c2 = order.get(things[1]).unwrap();
            a[2*i][2*c2] = -1.0;
            a[2*i+1][2*c2+1] = -1.0;
            let c3 = order.get(things[2]).unwrap();
            a[2*i][2*c3] = -1.0;
            a[2*i+1][2*c3+1] = -1.0;
        } else if instruction.contains("from") {
            let vars: Vec<&str> = instruction.split(" ").collect();
            let val: Vec<i32> = vars[2].split(",").map(|x| x.parse().unwrap()).collect();
            b[2*i] = val[0] as f32;
            b[2*i+1] = val[1] as f32;
            let c1 = order.get(vars[0]).unwrap();
            a[2*i][2*c1] = 1.0;
            a[2*i+1][2*c1+1] = 1.0;
            let c2 = order.get(vars[4]).unwrap();
            a[2*i][2*c2] = -1.0;
            a[2*i+1][2*c2+1] = -1.0;
        } else {
            let vars: Vec<&str> = instruction.split(" is at ").collect();
            let val: Vec<i32> = vars[1].split(",").map(|x| x.parse().unwrap()).collect();
            b[2*i] = val[0] as f32;
            b[2*i+1] = val[1] as f32;
            let c1 = order.get(vars[0]).unwrap();
            a[2*i][2*c1] = 1.0;
            a[2*i+1][2*c1+1] = 1.0;
        }
    }
    return (order, a, b)
}

fn swap(a: &mut Vec<Vec<f32>>, b: &mut Vec<f32>, i: usize, j: usize) {
    for c in 0..a[j].len() {
        let val = a[i][c];
        a[i][c] = a[j][c];
        a[j][c] = val;
    }
    let b_i = b[i];
    b[i] = b[j];
    b[j] = b_i
}

fn normalize(a: &mut Vec<Vec<f32>>, b: &mut Vec<f32>, i: usize, ci: usize) {
    let div = a[i][ci];
    for c in 0..a[i].len() {
        a[i][c] = a[i][c] / div;
    }
    b[i] = b[i] / div;
}

fn reduce(a: &mut Vec<Vec<f32>>, b: &mut Vec<f32>, i: usize, ci: usize, j: usize) {
    let mult = a[j][ci];
    for c in 0..a[j].len() {
        a[j][c] = a[j][c] - a[i][c] * mult;
    }
    b[j] = b[j] - b[i] * mult;
}

fn solve(a: &mut Vec<Vec<f32>>, b: &mut Vec<f32>) {
    let mut ci = 0;
    for i in 0..a.len() {
        if ci >= a[0].len() {
            println!("Ran out of columns on row {}: last {} rows should be all zeros", i, a.len()-i);
            break
        }
        // If diagonal does not have a value, try to find a row that does
        while a[i][ci] == 0.0 {
            if a[i][ci] == 0.0 {
                let mut swapped = false;
                for j in i+1..a.len() {
                    if a[j][ci] != 0.0 {
                        swap(a, b, i, j);
                        swapped = true;
                        break
                    }
                }
                if !swapped {
                    // If we did not succeed in finding a non-zero element in this column.
                    // Look in the next column
                    ci += 1;
                    if ci >= a[0].len() {
                        println!("Ran out of columns on row {}: last {} rows should be all zeros", i, a.len()-i);
                        break
                    }
                }
            }
        }
        if ci >= a[0].len() {
            break
        }
        if a[i][ci] != 1.0 {
            normalize(a, b, i, ci);
        }
        for j in i+1..a.len() {
            if a[j][ci] == 0.0 {
                continue
            }
            reduce(a, b, i, ci, j);
        }
        ci += 1;
    }
    // Matrix should now be in reduced echelon form
    // Try to remove extra parameters going up instead
    // to make the matrix as diagonal as possible.
    for di in 0..a.len() {
        let i = a.len()-1-di;
        let mut ci = a[i].len() - 1;
        while a[i][ci] == 0.0 {
            if ci == 0 {
                break
            }
            ci -= 1;
        }
        if ci == a[i].len() {
            continue;
        }
        for dj in di+1..a.len() {
            let j = a.len()-1-dj;
            if a[j][ci] != 0.0 {
                // println!("Reducing upwards");
                reduce(a, b, i, ci, j);
            }
        }
    }
}

fn main() {
    let instructions = read_lines::<String>("src/input/day7/input.txt").unwrap();

    let mut memory = HashMap::new();
    let location =  find_location("SHOVEL", &instructions, &mut memory);
    println!("Day 7, part 1: {},{}", location.0, location.1);

    let (order, mut a, mut b) = make_equations(&instructions);
    solve(&mut a, &mut b);
    
    if let Some(x_ind) = order.get("X") {
        for (i, row) in a.iter().enumerate() {
            if row[2*x_ind] != 0.0 {
                // Assume the equation did not depend on free variables.
                println!("Day 7, part 2: {},{}", b[i].round() as i32, b[i+1].round() as i32);
            }
        }
    } else {
        println!("No index for \"X\", is this the example input?");
    }
    
}