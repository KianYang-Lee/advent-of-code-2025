use std::fs;

fn read_input() -> String {
    let contents = fs::read_to_string("./input-short.txt").expect("should read input file");
    contents
}

fn parse(s: &str) -> (String, i32) {
    let dir: Vec<char> = s.chars().filter(|c| c.is_alphabetic()).collect();
    let dirs = String::from_iter(dir);
    let count_iter = s.chars().filter(|c| c.is_numeric());
    let count: i32 = String::from_iter(count_iter)
        .parse()
        .expect("should be integers");

    (dirs, count)
}

fn compute_zero_pass(curr: i32, dist: i32, to_right: bool) -> i32 {
    let max = 100;

    let first = if to_right { max - curr } else { curr };
    println!("{}", first);

    let remaining = dist - first;
    println!("{}", remaining);

    if remaining < 0 {
        return 0;
    }

    let result = ((remaining) / 100) + 1;

    if ((curr + dist) % 100 == 0) && result > 0 {
        return result - 1;
    }

    result
}

fn process_one(i: usize, s: &str, curr: i32, zero_count: i32) -> (i32, i32) {
    let (dir, count) = parse(s);

    let mut acc = curr;
    let hit_zero_count;

    println!("Round {}: Turn to {} of size {}", i, dir, count);
    if dir == "R" {
        acc = (curr + count) % 100;
    } else if dir == "L" {
        // TO ensure that it is always a positive number
        acc = (curr - count + 100) % 100;
    }

    if acc == 0 {
        hit_zero_count = 1;
    } else {
        hit_zero_count = 0;
    }

    let pass_zero_count = compute_zero_pass(curr, count, dir == "R");

    print!("pass: {}", pass_zero_count);
    print!("hit: {}", hit_zero_count);

    let zero_count = pass_zero_count + hit_zero_count + zero_count;

    println!("now at last pos: {}, zero count: {}", acc, zero_count);

    (acc, zero_count)
}

fn process(src: &String) {
    let start = 50;
    let mut acc = start;
    let ss = src.trim().split("\n");
    let mut zero_count = 0;
    for (i, s) in ss.into_iter().enumerate() {
        (acc, zero_count) = process_one(i, s, acc, zero_count);
    }

    println!("zero: {}", zero_count);
}

fn main() {
    let input = read_input();
    process(&input);
}
