use std::collections::HashMap;
use std::error::Error;

const INPUT: &str = "./inputs/day1.txt";

fn part1(ids: &[u32]) -> u32 {
    let mut counter: Vec<(u32, u32)> = ids
        .iter()
        .fold(HashMap::new(), |mut hm, id| {
            *hm.entry(*id).or_default() += 1;
            hm
        })
        .drain()
        .collect();

    counter.sort_unstable_by_key(|(_, b)| *b);
    counter.into_iter().rev().take(3).fold(1, |a, b| a * b.0)
}

fn part2(ids: &[u32]) -> u32 {
    let mut counter: Vec<(u32, u32)> = ids
        .iter()
        .fold(HashMap::new(), |mut hm, id| {
            *hm.entry(*id).or_default() += 1;
            hm
        })
        .drain()
        .collect();

    counter.sort_unstable_by_key(|(_, b)| *b);
    counter.into_iter().take(3).fold(1, |a, b| a * b.0)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = std::fs::read_to_string(INPUT)?;
    let ids = input
        .lines()
        .map(|line| line.parse::<u32>())
        .collect::<Result<Vec<_>, _>>()?;

    let part1 = part1(&ids);
    println!("First answer: {}", part1);

    let part2 = part2(&ids);
    println!("Second answer: {}", part2);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
        57\n\
        57\n\
        55\n\
        57\n\
        76\n\
        78\n\
        57\n\
        45\n\
        43\n\
        78\n\
        43\n\
        76\n\
        43\n\
        78\n\
        57\n\
        45\n\
        57\n\
        76\n\
        43\n\
        43\n\
        76\
    ";

    #[test]
    fn test_part1() {
        const EXPECTED: u32 = 186276;
        let ids = INPUT
            .lines()
            .map(|line| line.parse::<u32>())
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let result = part1(&ids);

        assert_eq!(EXPECTED, result);
    }

    #[test]
    fn test_part2() {
        const EXPECTED: u32 = 193050;
        let ids = INPUT
            .lines()
            .map(|line| line.parse::<u32>())
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let result = part2(&ids);

        assert_eq!(EXPECTED, result);
    }
}
