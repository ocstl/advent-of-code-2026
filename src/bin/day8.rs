use std::error::Error;

const INPUT: &str = "./inputs/day8.txt";

fn parse_input(input: &str) -> (&str, usize, usize) {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().split(':').last().unwrap().trim();
    let start = lines
        .next()
        .unwrap()
        .split(':')
        .last()
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let length = lines
        .next()
        .unwrap()
        .split(':')
        .last()
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    (seed, start, length)
}

fn generate_password(seed: &str, start: usize, length: usize) -> String {
    let mut seed = seed.bytes().collect::<Vec<u8>>();
    let mut n = 0;
    while seed.len() < start + length {
        let extension: Vec<u8> = seed.iter().skip(n).take(n + 1).rev().copied().collect();
        seed.extend(extension);
        n += 1;
    }

    unsafe { String::from_utf8_unchecked(seed.iter().skip(start - 1).take(length).copied().collect()) }
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = std::fs::read_to_string(INPUT)?;
    let (seed, start, length) = parse_input(&input);

    println!("First answer: {}", generate_password(seed, start, length));
    /*
    let second_answer = find_location(&instructions, "X");
    println!("Second answer: {},{}", second_answer.0, second_answer.1);
    */

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST: &str = "\
        Seed: abcde\n\
        Password start: 60\n\
        Password length: 8\
    ";

    #[test]
    fn test_part1() {
        let (seed, start, length) = parse_input(TEST);
        let result = generate_password(seed, start, length);
        let expected = "dceacbed";

        assert_eq!(result, expected);
    }
}
