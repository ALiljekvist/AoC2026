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

enum Case {
    Add,
    SubtractValue,
    SubtractAcc,
    Err
}

impl Case {
    fn op(&self, out: i64, val:i64) -> i64 {
        match self {
            Case::Add => {out - val}
            Case::SubtractValue => {out + val}
            Case::SubtractAcc => {val - out}
            _ => {0}
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Interval {
    min: i64,
    max: i64
}

impl Interval {
    fn map(&mut self, case: &Case, val: i64) {
        self.min = case.op(self.min, val);
        self.max = case.op(self.max, val);
        if self.min > self.max {
            (self.min, self.max) = (self.max, self.min)
        }
    }

    fn limit(&mut self, op: &str, val: i64) -> bool {
        match op {
            ">" => {
                if self.max <= val {
                    return false
                }
                if self.min < val {
                    self.min = val + 1
                }
                true
            }
            ">=" => {
                if self.max < val {
                    return false
                }
                if self.min < val {
                    self.min = val
                }
                true
            }
            "<" => {
                if self.min >= val {
                    return false
                }
                if self.max > val {
                    self.max = val - 1
                }
                true
            }
            "<=" => {
                if self.min > val {
                    return false
                }
                if self.max > val {
                    self.max = val
                }
                true
            }
            _ => {
                false
            }
        }
    }

    fn try_join(&mut self, other: &Self) -> bool {
        if self.max - other.min < -1 || other.max - self.min < -1 {
            return false
        }
        if other.max > self.max {
            self.max = other.max
        }
        if other.min < self.min {
            self.min = other.min
        }
        true
    }

    fn count(&self) -> i64 {
        return self.max - self.min + 1
    }
}

fn merge_intervals(intervals: &mut Vec<Interval>) {
    intervals.sort_unstable_by_key(|i| i.min);

    let mut joined_intervals: Vec<Interval> = Vec::new();
    for interval in intervals.into_iter() {
        if let Some(last) = joined_intervals.last_mut() {
            if last.try_join(interval) {
                continue
            }
        }
        joined_intervals.push(*interval)
    }

    *intervals = joined_intervals;
}

fn run_in_reverse_bfs(target: i64, program: &Vec<String>) -> i64 {
    let mut accs: Vec<Interval> = vec![Interval{min: target, max: target}];
    for line in program.iter().rev() {
        let mut next: Vec<Interval> = Vec::new();
        let instruction = line.strip_prefix("acc = ").unwrap();
        let parts: Vec<&str> = instruction.split(" if ").collect();
        let assignment: Vec<&str> = parts[0].split(" ").collect();
        let val = if assignment[0] == "acc" {assignment[2].parse::<i64>().unwrap()} else {assignment[0].parse::<i64>().unwrap()};
        let case = match assignment[1] {
            "+" => {
                // out = in + a/b <=> in = out - a/b
                Case::Add
            }
            "-" => {
                if assignment[0] == "acc" {
                    // out = inp - b <=> inp = out + b
                    Case::SubtractValue
                } else {
                    // out = b - inp <=> inp = b - out
                    Case::SubtractAcc
                }
            }
            _ => {Case::Err}
        };
        if parts.len() > 1 {
            // println!("{}: {} needed from {} with conditions {}", line_nbr, out, parts[0], parts[1]);
            let expression_parts: Vec<&str> = parts[1].split(" ").collect();
            // expression always on format "acc <operation> value", where operation is either > or <
            // Limit the intervals up/down and continue if possible.
            match expression_parts[1] {
                ">" => {
                    let lim = expression_parts[2].parse::<i64>().unwrap();
                    for int in accs.iter_mut() {
                        let mut inp = int.clone();
                        inp.map(&case, val);
                        if inp.limit(">", lim) {
                            next.push(inp);
                        }
                        if int.limit("<=", lim) {
                            next.push(*int);
                        }
                    }
                }
                "<" => {
                    let lim = expression_parts[2].parse::<i64>().unwrap();
                    for int in accs.iter_mut() {
                        let mut inp = int.clone();
                        inp.map(&case, val);
                        if inp.limit("<", lim) {
                            next.push(inp);
                        }
                        if int.limit(">=", lim) {
                            next.push(*int)
                        }
                    }
                }
                _ => {}
            }
        } else {
            // No if-statement, just continue
            // run_in_reverse(inp, line_nbr-1, program, count);
            for int in accs.iter_mut() {
                int.map(&case, val);
                next.push(*int);
            }
        }
        merge_intervals(&mut next);
        accs = next;

    }
    return accs.iter().map(|i| i.count()).sum()
}

fn main() {
    let program = read_lines::<String>("src/input/day11/input.txt").unwrap();

    println!("Day 11, part 1: {}", run(2026, &program));
    println!("Day 11, part 2: {}", run_in_reverse_bfs(2026, &program));
}