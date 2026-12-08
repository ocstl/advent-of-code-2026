use std::collections::HashMap;
use std::error::Error;
use z3::ast::{Int, Real};
use z3::{SatResult, Solver};

const INPUT: &str = "./inputs/day7.txt";

type Position = (i64, i64);
type Direction = (i64, i64);
type Name<'name> = &'name str;

#[derive(Debug, Clone, Copy)]
enum Instruction<'i> {
    Position(Position),
    Direction(Name<'i>, Direction),
    Between(Name<'i>, Name<'i>),
}

fn parse_input(s: &str) -> HashMap<&str, Vec<Instruction<'_>>> {
    let mut instructions: HashMap<&str, Vec<Instruction>> = HashMap::new();
    for line in s.lines() {
        let mut iter = line.split_whitespace();
        let name = iter.next().unwrap();
        let i = match iter.by_ref().nth(1).unwrap() {
            "at" => {
                let (x, y) = iter.next().unwrap().split_once(',').unwrap();

                Instruction::Position((x.parse().unwrap(), y.parse().unwrap()))
            }
            "between" => {
                let first = iter.next().unwrap();
                let second = iter.nth(1).unwrap();
                Instruction::Between(first, second)
            }
            s => {
                let (x, y) = s.split_once(',').unwrap();
                let from = iter.last().unwrap();
                Instruction::Direction(from, (x.parse().unwrap(), y.parse().unwrap()))
            }
        };
        instructions.entry(name).or_default().push(i);
    }
    instructions
}

fn find_location(instructions_map: &HashMap<&str, Vec<Instruction>>, target: &str) -> Position {
    // While part1 was simple, we find a number of 'issues' in the input. We can build a system of
    // equations to solve.
    let solver = Solver::new();
    let mut variables = HashMap::new();

    fn create_variables<'name>(
        variables: &mut HashMap<&'name str, (Real, Real)>,
        name: &'name str,
    ) -> (Real, Real) {
        variables
            .entry(name)
            .or_insert_with(|| {
                let x = Real::new_const(format!("{}_x", name));
                let y = Real::new_const(format!("{}_y", name));
                (x, y)
            })
            .clone()
    }

    let two = Real::from_int(&Int::from_i64(2));

    for (name, instructions) in instructions_map {
        let (nx, ny) = create_variables(&mut variables, name);
        for instruction in instructions {
            match instruction {
                Instruction::Position(pos) => {
                    solver.assert(nx.eq(Real::from_int(&Int::from_i64(pos.0))));
                    solver.assert(ny.eq(Real::from_int(&Int::from_i64(pos.1))));
                }
                Instruction::Direction(m, direction) => {
                    let (mx, my) = create_variables(&mut variables, m);
                    let dx = Real::from_int(&Int::from_i64(direction.0));
                    let dy = Real::from_int(&Int::from_i64(direction.1));
                    solver.assert(nx.eq(&mx + &dx));
                    solver.assert(ny.eq(&my + &dy));
                }
                Instruction::Between(a, b) => {
                    let (ax, ay) = create_variables(&mut variables, a);
                    let (bx, by) = create_variables(&mut variables, b);
                    solver.assert((&nx * &two).eq(&ax + &bx));
                    solver.assert((&ny * &two).eq(&ay + &by));
                }
            }
        }
    }

    assert_eq!(solver.check(), SatResult::Sat);
    let model = solver.get_model().unwrap();
    let (tx, ty) = &variables[target];
    let (nx, dx) = model.eval(tx, true).unwrap().as_rational().unwrap();
    let (ny, dy) = model.eval(ty, true).unwrap().as_rational().unwrap();

    (nx / dx, ny / dy)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = std::fs::read_to_string(INPUT)?;
    let instructions = parse_input(&input);

    let first_answer = find_location(&instructions, "SHOVEL");
    println!("First answer: {},{}", first_answer.0, first_answer.1);

    let second_answer = find_location(&instructions, "X");
    println!("Second answer: {},{}", second_answer.0, second_answer.1);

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
        let result = find_location(&instructions, "SHOVEL");
        let expected = (10185, 13797);

        assert_eq!(result, expected);
    }
}
