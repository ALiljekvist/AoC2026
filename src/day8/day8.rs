use aoc2026::input::read_lines;

fn find_password(seed: &String, start: usize, length: usize) -> String {
    let mut password = seed.clone();
    let mut N = 1;
    while password.len() < start+length {
        let extension: String = password[N-1..2*N-1].chars().into_iter().rev().collect();
        password.push_str(&extension);
        // There is a pattern here to use... If anyone looks at this I don't want to spoil it.
        println!("{}..{} of {}", N, 2*N, (N+1)*N/2+seed.len());
        N += 1
    }
    return password[start-1..start+length-1].to_string()
}

fn main() {
    let vals: Vec<String> = read_lines::<String>("src/input/day8/input.txt").unwrap()
        .iter().map(|s| s.split_once(": ").map(|(_,a)| a.to_string()).unwrap()).collect();
//     let vals: Vec<String> = "Seed: abcde
// Password start: 60
// Password length: 8".split("\n").map(|s| s.split_once(": ").map(|(_,a)| a.to_string()).unwrap()).collect();

    let (seed, mut start, length) = (vals[0].to_owned(), vals[1].parse::<usize>().unwrap(), vals[2].parse::<usize>().unwrap());
    println!("Day 8, part 1: {}", find_password(&seed, start, length));
    start = 100000000000000;
    println!("Day 8, part 1: {}", find_password(&seed, start, length));
}