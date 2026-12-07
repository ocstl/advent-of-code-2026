use std::collections::HashMap;
use std::error::Error;

const INPUT: &str = "./inputs/day7.txt";

type Position = (i32, i32);
type Direction = (i32, i32);
type Name<'name> = &'name str;

#[derive(Debug, Clone, Copy)]
enum Instruction<'i> {
    Position(Position),
    Direction(Name<'i>, Direction),
    Between(Name<'i>, Name<'i>),
}

fn parse_input(s: &str) -> HashMap<&str, Instruction<'_>> {
    s.lines()
        .map(|line| {
            let mut iter = line.split_whitespace();
            let name = iter.next().unwrap();
            match iter.by_ref().nth(1).unwrap() {
                "at" => {
                    let (x, y) = iter.next().unwrap().split_once(',').unwrap();
                    (
                        name,
                        Instruction::Position((x.parse().unwrap(), y.parse().unwrap())),
                    )
                }
                "between" => {
                    let first = iter.next().unwrap();
                    let second = iter.nth(1).unwrap();
                    (name, Instruction::Between(first, second))
                }
                s => {
                    let (x, y) = s.split_once(',').unwrap();
                    let from = iter.last().unwrap();
                    (
                        name,
                        Instruction::Direction(from, (x.parse().unwrap(), y.parse().unwrap())),
                    )
                }
            }
        })
        .collect()
}

fn find_position(instructions: &HashMap<&str, Instruction>, target: &str) -> Position {
    let mut positions = HashMap::new();

    fn recursive_fn<'f>(
        current: &'f str,
        instructions: &'f HashMap<&str, Instruction<'f>>,
        positions: &mut HashMap<&'f str, Position>,
    ) -> Position {
        if !positions.contains_key(current) {
            match instructions.get(current).unwrap() {
                Instruction::Position(pos) => {
                    positions.insert(current, *pos);
                }
                Instruction::Direction(target, d) => {
                    let target = recursive_fn(target, instructions, positions);
                    let pos = (d.0 + target.0, d.1 + target.1);
                    positions.insert(current, pos);
                }
                Instruction::Between(target1, target2) => {
                    let a = recursive_fn(target1, instructions, positions);
                    let b = recursive_fn(target2, instructions, positions);
                    let pos = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
                    positions.insert(current, pos);
                }
            }
        };

        *positions.get(current).unwrap()
    }

    recursive_fn(target, instructions, &mut positions)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = std::fs::read_to_string(INPUT)?;
    let instructions = parse_input(&input);

    let first_answer = find_position(&instructions, "SHOVEL");
    println!("First answer: {},{}", first_answer.0, first_answer.1);

    // let second_answer = find_position(&instructions, "X");
    // println!("Second answer: {}, {}", second_answer.0, second_answer.1);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST: &str = "\
        A is at 10606,13707\n\
        B is +17,-161 from A\n\
        C is -91,+60 from D\n\
        E is at 10379,13888\n\
        G is +0,-0 from H\n\
        SHOVEL is between F and C\n\
        F is at 9960,13817\n\
        D is between E and B\
    ";

    #[test]
    fn test_part1() {
        let instructions = parse_input(TEST);
        let result = find_position(&instructions, "SHOVEL");
        let expected = (10185, 13797);

        assert_eq!(result, expected);
    }
}
