use std::fs::read_to_string;
use std::collections::HashSet;

fn all_results_for_n_presses(buttons: &Vec<String>, all_results: &mut HashSet<i32>, to_try: HashSet<i32>, pressed: usize, max_presses: Option<usize>) {
    if to_try.is_empty() {
        return
    }
    *all_results = all_results.union(&to_try).map(|a| *a).collect();
    match max_presses {
        Some(max) => {if pressed == max {return}}
        None => {}
    }
    let mut new_results: HashSet<i32> = HashSet::new();
    for res in to_try.iter() {
        for button in buttons.iter() {
            let new_val = press_button(*res, button);
            if new_val.to_string().len() > 4 {
                continue
            }
            if all_results.contains(&new_val) {
                continue
            }
            new_results.insert(new_val);
        }
    }
    all_results_for_n_presses(buttons, all_results, new_results, pressed+1, max_presses)
}

fn press_button(curr: i32, button: &str) -> i32 {
    if button == "bksp" {
        return curr / 10;
    }
    if button == "oct" {
        let mut oct = 0;
        let mut curr_left = curr;
        let mut p = 0;
        while curr_left > 0 {
            let coeff = curr_left % 8;
            oct += 10_i32.pow(p) * coeff;
            curr_left /= 8;
            p += 1;
        }
        return oct
    }
    if button.contains("->") {
        let vals: Vec<&str> = button.split("->").collect();
        return curr.to_string().replace(vals[0], vals[1]).parse::<i32>().unwrap();
    }
    if button.contains("/") {
        return curr / button[1..].parse::<i32>().unwrap();
    }
    if button.contains("*") {
        return curr * button[1..].parse::<i32>().unwrap();
    }
    return curr * 10 + button.parse::<i32>().unwrap()
}

fn main() {
    let buttons: Vec<String> = read_to_string("src/input/day5/input.txt")
        .unwrap()
        .replace("\n", "")
        .split(" ")
        .map(|a| a[1..a.len()-1].to_string())
        .collect();

    let mut results: HashSet<i32> = HashSet::new();
    all_results_for_n_presses(&buttons, &mut results, HashSet::from([0]),0, Some(3));
    println!("Day 5, part 1: {}", results.iter().sum::<i32>());
    let mut results: HashSet<i32> = HashSet::new();
    all_results_for_n_presses(&buttons, &mut results, HashSet::from([0]), 0, None);
    println!("Day 5, part 2: {}", results.iter().sum::<i32>());
}