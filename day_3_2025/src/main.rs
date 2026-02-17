use std::fs;

fn main() {
    let length_constraint = 2;

    let lines = read_file();

    let mut acc = 0;
    for line in lines {
        for i in 0..length_constraint {
            let (largest, idx) = find_largest_num(&line, length_constraint - i);
            let substr = &line[idx + 1..];
            let (second, second_idx) = find_largest_num(substr, length_constraint - 1);

            acc += largest * 10 + second;
        }
    }

    println!("{}", acc);
}

fn find_largest_num(s: &str, len_constraint: usize) -> (u32, usize) {
    let length = s.len();
    let end_idx = length - (len_constraint - 1);
    let substr = &s[..end_idx];

    let digits = substr.chars().map(|x| x.to_digit(10).unwrap());

    let mut max = 0;
    let mut idx = 0;

    for (i, digit) in digits.enumerate() {
        if digit > max {
            max = digit;
            idx = i;
        }
    }

    (max, idx)
}

fn read_file() -> Vec<String> {
    let s = fs::read_to_string("./input.txt").expect("input file should be there");
    let lines: Vec<String> = s.lines().map(|x| x.to_owned()).collect();

    lines
}

#[cfg(test)]
mod tests {
    use crate::find_largest_num;

    #[test]
    fn test_find_largest_num() {
        assert_eq!(find_largest_num("987654321111111", 2), (9, 0));
        assert_eq!(find_largest_num("811111111111119", 2), (8, 0));
        assert_eq!(find_largest_num("234234234234278", 2), (7, 13));
    }
}
