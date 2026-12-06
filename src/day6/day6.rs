use aoc2026::input::read_lines;
use std::{collections::HashMap, vec};
use light::Light;
// Use StrFrom impl to utilize parsing 
mod light;

fn find_edge(start: i32, starting_dir: i32, lights: &HashMap<i32, Light>) -> Vec<i32> {
    let mut side: Vec<i32> = Vec::new();
    side.push(start);
    let mut prev = start;
    let mut next = lights.get(&starting_dir).unwrap();
    while next.connected.len() != 2 {
        side.push(next.id);
        // Find next connection on the edge (should only be one)
        let conns: Vec<&Light> = next.connected.iter().map(|n| lights.get(n).unwrap()).filter(|n| n.connected.len() < 4 && n.id != prev).collect();
        prev = next.id;
        next = conns[0];
    }
    side.push(next.id);
    return side
}

fn find_connected_side(start: i32, last_side: &Vec<i32>, lights: &HashMap<i32, Light>) -> Vec<i32> {
    let mut new_side = Vec::new();
    let mut i = 1;
    let mut next = lights.get(&start).unwrap();
    while i < last_side.len() {
        new_side.push(next.id);
        // Find next connection on the edge (should only be one)
        let conns: Vec<&Light> = next.connected.iter().map(|n| lights.get(n).unwrap()).filter(|n| n.connected.contains(&last_side[i]) && !last_side.contains(&n.id)).collect();
        i += 1;
        next = conns[0];
    }
    new_side.push(next.id);
    return new_side;
}

fn fill_grid(start: i32, lights: &HashMap<i32, Light>) -> Vec<Vec<i32>> {
    let mut grid: Vec<Vec<i32>> = Vec::new();
    let corner = lights.get(&start).unwrap();
    // Find first side
    let mut side = find_edge(start, corner.connected[0], lights);
    grid.push(side.clone());
    // Iterate and fill in the connected side until we find the next corner in one direction.
    let search_edge = find_edge(start, corner.connected[1], lights);
    for (i, next_light) in search_edge.iter().enumerate() {
        if i == 0 {
            // already handled the first row
            continue;
        }
        side = find_connected_side(*next_light, &side, lights);
        grid.push(side.clone());
    }
    return grid
}

fn find_coordinates(grid: &Vec<Vec<i32>>) -> HashMap<i32, (i32,i32)> {
    let mut coordinates = HashMap::new();
    for (r, col) in grid.iter().enumerate() {
        for (c, v) in col.iter().enumerate() {
            match v {
                1 | 2 | 3 | 7| 2026 => {coordinates.insert(*v, (r as i32, c as i32));}
                _ => {}
            }
        }
    }
    return coordinates
}

fn rotate(coords: &HashMap<i32, (i32,i32)>, size: usize) -> HashMap<i32, (i32,i32)> {
    let mut new_coord = coords.clone();
    for (v, (r,c)) in coords.iter() {
        new_coord.insert(*v, (*c, size as i32 - r - 1));
    }
    return new_coord
}

fn flip(coords: &HashMap<i32, (i32,i32)>, size: usize) -> HashMap<i32, (i32,i32)> {
    let mut new_coord = coords.clone();
    for (v, (r,c)) in coords.iter() {
        new_coord.insert(*v, (*r, size as i32 - c - 1));
    }
    return new_coord
}

fn translate(coords: &HashMap<i32, (i32,i32)>, base: &(i32, i32)) ->  HashMap<i32, (i32,i32)> {
    let c1 = coords.get(&1).unwrap();
    let (dx, dy) = (base.0 - c1.0, base.1 - c1.1);
    return coords.iter().map(|(v, (x, y))| (*v, (*x+dx, *y+dy))).collect()
}

fn validate_orientation(coordinates: &HashMap<i32, (i32,i32)>, to_find: i32) -> Option<(i32, i32)> {
    let mapping: HashMap<i32, (i32, i32)> = HashMap::from([(1, (47,30)), (2, (29,59)), (3, (56,35))]);
    let translated = translate(coordinates, mapping.get(&1).unwrap());
    
    for i in 1..4 {
        if translated.get(&i).unwrap() != mapping.get(&i).unwrap() {
            return None
        }
    }
    return Some(*translated.get(&to_find).unwrap())
}

fn find_coordinate(grid: &Vec<Vec<i32>>, to_find: i32) -> (i32, i32) {
    let mut coords = find_coordinates(grid);
    for _ in 0..4 {
        match validate_orientation(&coords, to_find) {
            Some(c) => {return c}
            None => {}
        }
        coords = rotate(&coords, grid.len());
    }
    coords = flip(&coords, grid.len());
    for _ in 0..4 {
        match validate_orientation(&coords, to_find) {
            Some(c) => {return c}
            None => {}
        }
        coords = rotate(&coords, grid.len());
    }
    return *coords.get(&to_find).unwrap()
}

fn main() {
    let instructions = read_lines::<Light>("src/input/day6/input.txt").unwrap();

    let mut lights: HashMap<i32, Light> = HashMap::new();
    for light in instructions.into_iter() {
        for id in light.connected.iter() {
            if lights.contains_key(&id) {
                lights.get_mut(&id).unwrap().connected.push(light.id);
            }   else {
                lights.insert(*id, Light { id: *id, connected: vec![light.id] });
            }
        }
        if lights.contains_key(&light.id) {
            lights.get_mut(&light.id).unwrap().merge(light);
        }   else {
            lights.insert(light.id, light);
        }
    }

    let corners: Vec<i32> = lights.values().filter(|a| a.connected.len() == 2).map(|c| c.id).collect();
    let grid = fill_grid(corners[0], &lights);
    println!("Day 6, part 1: {}", grid[grid.len()/2][grid.len()/2]);
    let final_coordinate = find_coordinate(&grid, 2026);
    println!("Day 6, part 2: {},{}", final_coordinate.0, final_coordinate.1);
}