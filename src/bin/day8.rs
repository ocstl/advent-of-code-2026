use std::error::Error;

const INPUT: &str = "./inputs/day8.txt";

fn parse_input(input: &str) -> (&str, usize, usize) {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().split(':').next_back().unwrap().trim();
    let start = lines
        .next()
        .unwrap()
        .split(':')
        .next_back()
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let length = lines
        .next()
        .unwrap()
        .split(':')
        .next_back()
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    (seed, start, length)
}

fn generate_password(seed: &str, start: usize, length: usize) -> String {
    // The naive approach for part1 is impossible for part2. But we can use the recurrence
    // relation to figure the index in the seed.
    // Consider that the initial seed is N characters long.
    //  - After 1 step, it is N + T(1) characters long
    //  - After 2 step, it is N + T(2) characters long
    // And so on. Here, T(x) is the xth triangle number. So, we only have to keep track of the index
    // from which it came from, keeping in mind that the strings are reversed.
    let seed = seed.bytes().collect::<Vec<u8>>();
    let seed_length = seed.len();

    let password: Vec<u8> = (0..length)
        .map(|p| {
            let mut target = start + p - 1;
            while target >= seed_length {
                let i = ((8 * (target - seed_length) + 1).isqrt() - 1) / 2 + 1;
                let len = seed_length + i * (i + 1) / 2;
                target = 2 * i - 2 - (target - (len - i));
            }
            seed[target]
        })
        .collect();

    String::from_utf8(password).unwrap()
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = std::fs::read_to_string(INPUT)?;
    let (seed, start, length) = parse_input(&input);

    println!("First answer: {}", generate_password(seed, start, length));
    println!(
        "Second answer: {}",
        generate_password(seed, 100000000000000 + start, length)
    );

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

    #[test]
    fn test_part2() {
        let (seed, start, length) = parse_input(TEST);
        let result = generate_password(seed, 100000000000000 + start, length);
        let expected = "edebcaac";

        assert_eq!(result, expected);
    }
}
