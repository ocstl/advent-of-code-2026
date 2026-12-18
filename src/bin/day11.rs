use std::error::Error;
use std::str::FromStr;

const INPUT: &str = "./inputs/day11.txt";

#[derive(Debug, Clone, Copy, PartialEq)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Instruction {
    Add(i64, Option<Condition>),
    Subtract(i64, Option<Condition>),
}

impl Instruction {
    fn condition(self) -> Option<Condition> {
        match self {
            Instruction::Add(_, y) => y,
            Instruction::Subtract(_, y) => y,
        }
    }
}

impl FromStr for Instruction {
    type Err = Box<dyn Error>;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut values = s.split_whitespace().filter_map(|v| v.parse().ok());
        let value = values.next().expect("no value");
        let condition = if s.contains("if") {
            if s.contains('<') {
                Some(Condition::LessThan(values.next().expect("no value")))
            } else {
                Some(Condition::GreaterThan(values.next().expect("no value")))
            }
        } else {
            None
        };

        if s.contains('+') {
            Ok(Instruction::Add(value, condition))
        } else {
            Ok(Instruction::Subtract(value, condition))
        }
    }
}

trait Accumulator {
    fn execute(self, instruction: &Instruction) -> Self;
}

impl Accumulator for i64 {
    fn execute(self, instruction: &Instruction) -> Self {
        if let Some(condition) = instruction.condition() {
            match condition {
                Condition::LessThan(x) if self >= x => return self,
                Condition::GreaterThan(x) if self <= x => return self,
                _ => (),
            }
        }

        match instruction {
            Instruction::Add(value, _) => self + value,
            Instruction::Subtract(value, _) => value - self,
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = std::fs::read_to_string(INPUT)?;
    let instructions = input
        .lines()
        .map(|line| line.parse::<Instruction>())
        .collect::<Result<Vec<_>, _>>()?;

    let part1 = instructions
        .iter()
        .fold(2026, |acc, instruction| acc.execute(instruction));
    println!("First answer: {}", part1);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
        acc = acc + 48 if acc < 460\n\
        acc = 1538 - acc\n\
        acc = 2109 - acc if acc > 1055\n\
        acc = acc + 513\n\
        acc = acc + -8 if acc > 1554\n\
        acc = 3937 - acc\n\
        acc = 4773 - acc if acc > 2385\n\
        acc = acc + 1 if acc > 2380\n\
        acc = 4765 - acc if acc < 2382\n\
        acc = acc + -1 if acc < 2384\n\
        acc = 4769 - acc if acc < 2385\n\
        acc = acc + -359\
    ";

    #[test]
    fn test_part1() {
        let instructions = INPUT
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<Instruction>, _>>()
            .unwrap();

        let result = instructions
            .iter()
            .fold(2026, |acc, instruction| acc.execute(instruction));
        assert_eq!(result, 3545);
    }
}
