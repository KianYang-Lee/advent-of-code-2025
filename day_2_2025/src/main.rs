use std::fs;

fn main() {
    println!("Hello, world!");
    let s = fs::read_to_string("./input.txt").expect("input.txt should exist");
    let acc = compute(&s);
    print!("{}", acc);
}

fn is_repeated(s: &str) -> bool {
    let length = s.len();

    if length % 2 > 0 {
        return false;
    }

    let half = length / 2;

    let first_half = &s[..half];
    let second_half = &s[half..];

    first_half == second_half
}

fn parse(s: &str) -> Vec<(u64, u64)> {
    let ranges: Vec<(u64, u64)> = s
        .trim()
        .split(',')
        .filter_map(|s| {
            let (start, end) = s.split_once('-').unwrap();
            let start = start.parse::<u64>().unwrap();
            let end = end.parse::<u64>().unwrap();
            Some((start, end))
        })
        .collect();

    ranges
}

fn compute(s: &str) -> u64 {
    let parsed = parse(s);

    let mut acc = 0;
    for p in parsed {
        for i in p.0..=p.1 {
            if is_repeated_substring(&i.to_string()) {
                acc += i;
            }
        }
    }

    acc
}

fn is_repeated_substring(s: &str) -> bool {
    let length = s.len();
    let half = length / 2;

    for i in 0..half {
        let idx = i + 1;
        let repeat = length / idx;
        let substr = &s[..idx];
        let actual = substr.repeat(repeat);
        if s == actual {
            return true;
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use crate::{is_repeated, is_repeated_substring};

    #[test]
    fn test_is_repeated() {
        assert_eq!(is_repeated("11"), true);
        assert_eq!(is_repeated("22"), true);
        assert_eq!(is_repeated("1010"), true);
        assert_eq!(is_repeated("12"), false);
        assert_eq!(is_repeated("123"), false);
    }

    #[test]
    fn test_is_repeated_substring() {
        assert_eq!(is_repeated_substring("11"), true);
        assert_eq!(is_repeated_substring("1111111"), true);
        assert_eq!(is_repeated_substring("123123123"), true);
        assert_eq!(is_repeated_substring("1231"), false);
    }
}
