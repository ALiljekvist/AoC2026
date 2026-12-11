use aoc2026::input::read_lines;

fn run(input:i64, program: &Vec<String>) -> i64 {
    let mut acc = input;
    for line in program {
        let instruction = line.strip_prefix("acc = ").unwrap();
        let parts: Vec<&str> = instruction.split(" if ").collect();
        if parts.len() > 1 {
            let expression_parts: Vec<&str> = parts[1].split(" ").collect();
            // expression always on format "acc <operation> value", where operation is either > or <
            match expression_parts[1] {
                ">" => { if acc <= expression_parts[2].parse::<i64>().unwrap() {continue} }
                "<" => { if acc >= expression_parts[2].parse::<i64>().unwrap() {continue} }
                _ => {return -1}
            }
        }
        let assignment: Vec<&str> = parts[0].split(" ").collect();
        let a = if assignment[0] == "acc" {acc} else {assignment[0].parse::<i64>().unwrap()};
        let b = if assignment[2] == "acc" {acc} else {assignment[2].parse::<i64>().unwrap()};
        match assignment[1] {
            "+" => {acc = a + b}
            "-" => {acc = a - b}
            _ => {return -1}
        }
    }
    return acc
}

fn run_2(lower: i64, higher: i64, line_nbr: usize, program: &Vec<String>) -> usize {
    // Too many to count individually (I think), so make sure the search space is limited by the if-statements
    return 0
}

fn main() {
    let program = read_lines::<String>("src/input/day11/input.txt").unwrap();
    let program: Vec<String> = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359".split("\n").map(|s| s.to_string()).collect();

    println!("Day 11, part 1: {}", run(2026, &program));
    println!("Day 11, part 2: {}", run_2(i64::MIN/2, i64::MAX/2, 0, &program))
}