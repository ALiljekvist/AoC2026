use aoc2026::input::read_lines;

fn find_password(seed: &String, start: usize, length: usize) -> String {
    let mut password = seed.clone();
    let mut n = 1;
    while password.len() < start+length {
        let extension: String = password[n-1..2*n-1].chars().into_iter().rev().collect();
        password.push_str(&extension);
        n += 1;
    }
    return password[start-1..start+length-1].to_string()
}

fn n_to_len(seed_len: usize, n: i64) -> i64 {
    return seed_len as i64 + ((n+1)*n)/2
}

fn find_password_fast(seed: &String, low: i64, high: i64, mirrored: bool) -> String {
    let mut n = 1;
    while n_to_len(seed.len(), n) - 1 <= high {
        n += 1;
    }
    if low <= n_to_len(seed.len(), n-1) - 1 {
        let mut pass = find_password(seed, low as usize + 1, (high-low) as usize);
        if mirrored {
            pass = pass.chars().into_iter().rev().collect();
        }
        return pass;
    }
    let dh = n_to_len(seed.len(), n) - 1 - high;
    let dl = n_to_len(seed.len(), n) - 1 - low;
    return find_password_fast(seed, n + dh, n + dl, !mirrored)
}

fn main() {
    let vals: Vec<String> = read_lines::<String>("src/input/day8/input.txt").unwrap()
        .iter().map(|s| s.split_once(": ").map(|(_,a)| a.to_string()).unwrap()).collect();

    let (seed, mut start, length) = (vals[0].to_owned(), vals[1].parse::<usize>().unwrap(), vals[2].parse::<usize>().unwrap());
    println!("Day 8, part 1: {}", find_password(&seed, start, length));
    start += 100000000000000;
    println!("Day 8, part 2: {}", find_password_fast(&seed, start as i64 - 1, (start+length) as i64 - 1, false));
}