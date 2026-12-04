use aoc2026::input::read_lines;
use std::collections::HashMap;

fn min_printing_instruction(barcode: &str) -> usize {
    for i in 1..barcode.len() {
        let mut instruction_set: HashMap<usize, char> = HashMap::new();
        let mut okay = true;
        for (j, color) in barcode.chars().enumerate() {
            if color == '?' {
                continue
            }
            let ji = j % i;
            match instruction_set.get(&ji) {
                Some(other_color) => {
                    if &color != other_color {
                        okay = false;
                        break
                    }
                }
                None => {
                    instruction_set.insert(ji, color);
                },
            }
        }
        if okay {
            return i
        }
    }
    // Worst case you have to print the entire barcode
    return barcode.len()
}

fn main() {
    let barcodes = read_lines::<String>("src/input/day4/input.txt").unwrap();
    println!("Day 4, part 1: {}", barcodes.iter().map(|c| min_printing_instruction(c)).sum::<usize>());
    let big_barcode = barcodes.join("");
    println!("Day 4, part 2: {}", min_printing_instruction(&big_barcode));
}