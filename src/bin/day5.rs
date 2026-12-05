use radixal::IntoDigits;
use std::collections::HashSet;
use std::error::Error;
use std::str::FromStr;

const INPUT: &str = "./inputs/day5.txt";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = Box<dyn Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim().trim_prefix('[').trim_suffix(']');
        if s.contains("->") {
            let (a, b) = s.split_once("->").unwrap();
            return Ok(Button::Replace(a.parse()?, b.parse()?));
        }

        match s {
            "oct" => Ok(Button::Octal),
            "bksp" => Ok(Button::Backspace),
            s if s.starts_with('*') => Ok(Button::Multiply(s.trim_prefix('*').parse()?)),
            s if s.starts_with('/') => Ok(Button::Divide(s.trim_prefix('/').parse()?)),
            _ => Ok(Button::Append(s.parse()?)),
        }
    }
}

impl std::ops::Add<Button> for u32 {
    type Output = u32;
    fn add(self, rhs: Button) -> Self::Output {
        match rhs {
            Button::Append(n) => self * 10 + n,
            Button::Multiply(n) => self * n,
            Button::Divide(n) => self / n,
            Button::Replace(n, m) => self
                .into_decimal_digits()
                .map(|d| if d == n { m } else { d })
                .fold(0, |acc, d| acc * 10 + d),
            Button::Octal => self.into_digits(8).unwrap().fold(0, |acc, d| acc * 10 + d),
            Button::Backspace => self / 10,
        }
    }
}

fn part1(buttons: &[Button]) -> u32 {
    // At most 3 buttons, means we need to keep track of less than 3. But, no need to revisit
    // each time.
    let mut displays = HashSet::new();
    let mut to_do = HashSet::from([0]);

    for _ in 0..3 {
        to_do = to_do
            .into_iter()
            .flat_map(|d| buttons.iter().map(move |b| d + *b))
            .collect();
        displays.extend(to_do.clone());
    }

    displays.into_iter().sum()
}

fn part2(buttons: &[Button]) -> u32 {
    // DFS, with 4 digits top.
    let mut displays = HashSet::new();
    let mut to_do = vec![0];

    while let Some(d) = to_do.pop() {
        if d.nbr_decimal_digits() <= 4 && displays.insert(d) {
            to_do.extend(buttons.iter().map(move |b| d + *b));
        }
    }

    displays.into_iter().sum()
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = std::fs::read_to_string(INPUT)?;
    let buttons = input
        .split_whitespace()
        .map(Button::from_str)
        .collect::<Result<Vec<_>, _>>()?;

    println!("First answer: {}", part1(&buttons));
    println!("Second answer: {}", part2(&buttons));

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const TEST: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part1() {
        let buttons = TEST
            .split_whitespace()
            .map(Button::from_str)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(part1(&buttons), 4268);
    }

    #[test]
    fn test_part2() {
        let buttons = TEST
            .split_whitespace()
            .map(Button::from_str)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(part2(&buttons), 35332647);
    }
}
