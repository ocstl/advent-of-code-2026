use advent_of_code_2026::grid::{Direction, Grid, Position};
use std::error::Error;
use std::str::FromStr;

const INPUT: &str = "./inputs/day9.txt";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
enum Tile {
    Obstruction = b'#',
    DamagedTrace = b'.',
    VerticalTrace = b'|',
    HorizontalTrace = b'-',
    DownRightTrace = b'F',
    DownLeftTrace = b'7',
    UpRightTrace = b'L',
    UpLeftTrace = b'J',
}

impl Tile {
    fn print_time(self) -> usize {
        match self {
            Tile::Obstruction => 0,
            Tile::DamagedTrace => 0,
            Tile::VerticalTrace => 2,
            Tile::HorizontalTrace => 3,
            Tile::DownRightTrace => 5,
            Tile::DownLeftTrace => 7,
            Tile::UpRightTrace => 11,
            Tile::UpLeftTrace => 13,
        }
    }
}

impl TryFrom<u8> for Tile {
    type Error = Box<dyn Error>;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            b'#' => Ok(Tile::Obstruction),
            b'.' => Ok(Tile::DamagedTrace),
            b'|' => Ok(Tile::VerticalTrace),
            b'-' => Ok(Tile::HorizontalTrace),
            b'F' => Ok(Tile::DownRightTrace),
            b'7' => Ok(Tile::DownLeftTrace),
            b'L' => Ok(Tile::UpRightTrace),
            b'J' => Ok(Tile::UpLeftTrace),
            _ => Err(format!("Invalid tile: {}", value).into()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Mainboard(Grid<Tile>);

impl Mainboard {
    fn print_time(&self) -> usize {
        self.0
            .iter()
            .map(|(p, t)| (1 + p.y() + 1000 * p.x()) * t.print_time())
            .sum()
    }

    fn deduce_shapes(&mut self) -> &mut Self {
        // Keep going over the damaged traces, until we can no longer fix any.
        // We can start with the corners.
        let mut changes = vec![
            (Position::new(0, 0), Tile::DownRightTrace),
            (Position::new(self.0.width() - 1, 0), Tile::DownLeftTrace),
            (Position::new(0, self.0.height() - 1), Tile::UpRightTrace),
            (
                Position::new(self.0.width() - 1, self.0.height() - 1),
                Tile::UpLeftTrace,
            ),
        ];

        while !changes.is_empty() {
            for (p, t) in changes.drain(..) {
                *self.0.get_mut(p).unwrap() = t;
            }

            for position in self.0.iter().filter_map(|(p, &t)| {
                if t == Tile::DamagedTrace {
                    Some(p)
                } else {
                    None
                }
            }) {
                // Left, Right, Up, Down tiles. Check a possible connection (treat outside the
                // grid the same as an obstruction), with 3 possibilities:
                //  - Some(true): we know there is a connection.
                //  - Some(false): there might be a connection (damaged), unknown.
                //  - None: there cannot be a connection (obstruction, outside the grid or tile).
                let left = (position + Direction::Left)
                    .and_then(|p| self.0.get(p))
                    .and_then(|&t| match t {
                        Tile::UpRightTrace | Tile::DownRightTrace | Tile::HorizontalTrace => {
                            Some(true)
                        }
                        Tile::DamagedTrace => Some(false),
                        _ => None,
                    });
                let right = (position + Direction::Right)
                    .and_then(|p| self.0.get(p))
                    .and_then(|&t| match t {
                        Tile::UpLeftTrace | Tile::DownLeftTrace | Tile::HorizontalTrace => {
                            Some(true)
                        }
                        Tile::DamagedTrace => Some(false),
                        _ => None,
                    });
                let up = (position + Direction::Up)
                    .and_then(|p| self.0.get(p))
                    .and_then(|&t| match t {
                        Tile::DownRightTrace | Tile::DownLeftTrace | Tile::VerticalTrace => {
                            Some(true)
                        }
                        Tile::DamagedTrace => Some(false),
                        _ => None,
                    });
                let down = (position + Direction::Down)
                    .and_then(|p| self.0.get(p))
                    .and_then(|&t| match t {
                        Tile::UpLeftTrace | Tile::UpRightTrace | Tile::VerticalTrace => Some(true),
                        Tile::DamagedTrace => Some(false),
                        _ => None,
                    });

                // We get 81 possibilities.
                if let Some(connector) = match (left, right, up, down) {
                    (Some(true), Some(true), Some(true), Some(true)) => {
                        unreachable!("too many connections")
                    }
                    (Some(true), Some(true), Some(true), Some(false)) => {
                        unreachable!("too many connections")
                    }
                    (Some(true), Some(true), Some(true), None) => {
                        unreachable!("too many connections")
                    }
                    (Some(true), Some(true), Some(false), Some(true)) => {
                        unreachable!("too many connections")
                    }
                    (Some(true), Some(true), Some(false), Some(false)) => {
                        Some(Tile::HorizontalTrace)
                    }
                    (Some(true), Some(true), Some(false), None) => Some(Tile::HorizontalTrace),
                    (Some(true), Some(true), None, Some(true)) => {
                        unreachable!("too many connections")
                    }
                    (Some(true), Some(true), None, Some(false)) => Some(Tile::HorizontalTrace),
                    (Some(true), Some(true), None, None) => Some(Tile::HorizontalTrace),
                    (Some(true), Some(false), Some(true), Some(true)) => {
                        unreachable!("too many connections")
                    }
                    (Some(true), Some(false), Some(true), Some(false)) => Some(Tile::UpLeftTrace),
                    (Some(true), Some(false), Some(true), None) => Some(Tile::UpLeftTrace),
                    (Some(true), Some(false), Some(false), Some(true)) => Some(Tile::DownLeftTrace),
                    (Some(true), Some(false), Some(false), Some(false)) => None,
                    (Some(true), Some(false), Some(false), None) => None,
                    (Some(true), Some(false), None, Some(true)) => Some(Tile::DownLeftTrace),
                    (Some(true), Some(false), None, Some(false)) => None,
                    (Some(true), Some(false), None, None) => Some(Tile::HorizontalTrace),
                    (Some(true), None, Some(true), Some(true)) => {
                        unreachable!("too many connections")
                    }
                    (Some(true), None, Some(true), Some(false)) => Some(Tile::UpLeftTrace),
                    (Some(true), None, Some(true), None) => Some(Tile::UpLeftTrace),
                    (Some(true), None, Some(false), Some(true)) => Some(Tile::DownLeftTrace),
                    (Some(true), None, Some(false), Some(false)) => None,
                    (Some(true), None, Some(false), None) => Some(Tile::UpLeftTrace),
                    (Some(true), None, None, Some(true)) => Some(Tile::DownLeftTrace),
                    (Some(true), None, None, Some(false)) => Some(Tile::DownLeftTrace),
                    (Some(true), None, None, None) => unreachable!("too few connections"),
                    (Some(false), Some(true), Some(true), Some(true)) => {
                        unreachable!("too many connections")
                    }
                    (Some(false), Some(true), Some(true), Some(false)) => Some(Tile::UpRightTrace),
                    (Some(false), Some(true), Some(true), None) => Some(Tile::UpRightTrace),
                    (Some(false), Some(true), Some(false), Some(true)) => {
                        Some(Tile::DownRightTrace)
                    }
                    (Some(false), Some(true), Some(false), Some(false)) => None,
                    (Some(false), Some(true), Some(false), None) => None,
                    (Some(false), Some(true), None, Some(true)) => Some(Tile::DownRightTrace),
                    (Some(false), Some(true), None, Some(false)) => None,
                    (Some(false), Some(true), None, None) => Some(Tile::HorizontalTrace),
                    (Some(false), Some(false), Some(true), Some(true)) => Some(Tile::VerticalTrace),
                    (Some(false), Some(false), Some(true), Some(false)) => None,
                    (Some(false), Some(false), Some(true), None) => None,
                    (Some(false), Some(false), Some(false), Some(true)) => None,
                    (Some(false), Some(false), Some(false), Some(false)) => None,
                    (Some(false), Some(false), Some(false), None) => None,
                    (Some(false), Some(false), None, Some(true)) => None,
                    (Some(false), Some(false), None, Some(false)) => None,
                    (Some(false), Some(false), None, None) => Some(Tile::HorizontalTrace),
                    (Some(false), None, Some(true), Some(true)) => Some(Tile::VerticalTrace),
                    (Some(false), None, Some(true), Some(false)) => None,
                    (Some(false), None, Some(true), None) => Some(Tile::UpLeftTrace),
                    (Some(false), None, Some(false), Some(true)) => None,
                    (Some(false), None, Some(false), Some(false)) => None,
                    (Some(false), None, Some(false), None) => Some(Tile::UpLeftTrace),
                    (Some(false), None, None, Some(true)) => Some(Tile::DownLeftTrace),
                    (Some(false), None, None, Some(false)) => Some(Tile::DownLeftTrace),
                    (Some(false), None, None, None) => unreachable!("too few connections"),
                    (None, Some(true), Some(true), Some(true)) => {
                        unreachable!("too many connections")
                    }
                    (None, Some(true), Some(true), Some(false)) => Some(Tile::UpRightTrace),
                    (None, Some(true), Some(true), None) => Some(Tile::UpRightTrace),
                    (None, Some(true), Some(false), Some(true)) => Some(Tile::DownRightTrace),
                    (None, Some(true), Some(false), Some(false)) => None,
                    (None, Some(true), Some(false), None) => Some(Tile::UpRightTrace),
                    (None, Some(true), None, Some(true)) => Some(Tile::DownRightTrace),
                    (None, Some(true), None, Some(false)) => Some(Tile::DownRightTrace),
                    (None, Some(true), None, None) => unreachable!("too few connections"),
                    (None, Some(false), Some(true), Some(true)) => Some(Tile::VerticalTrace),
                    (None, Some(false), Some(true), Some(false)) => None,
                    (None, Some(false), Some(true), None) => Some(Tile::UpRightTrace),
                    (None, Some(false), Some(false), Some(true)) => None,
                    (None, Some(false), Some(false), Some(false)) => None,
                    (None, Some(false), Some(false), None) => Some(Tile::UpRightTrace),
                    (None, Some(false), None, Some(true)) => Some(Tile::DownRightTrace),
                    (None, Some(false), None, Some(false)) => Some(Tile::DownRightTrace),
                    (None, Some(false), None, None) => unreachable!("too few connections"),
                    (None, None, Some(true), Some(true)) => Some(Tile::VerticalTrace),
                    (None, None, Some(true), Some(false)) => Some(Tile::VerticalTrace),
                    (None, None, Some(true), None) => unreachable!("too few connections"),
                    (None, None, Some(false), Some(true)) => Some(Tile::VerticalTrace),
                    (None, None, Some(false), Some(false)) => Some(Tile::VerticalTrace),
                    (None, None, Some(false), None) => unreachable!("too few connections"),
                    (None, None, None, Some(true)) => unreachable!("too few connections"),
                    (None, None, None, Some(false)) => unreachable!("too few connections"),
                    (None, None, None, None) => unreachable!("too few connections"),
                } {
                    changes.push((position, connector));
                }
            }
        }

        self
    }
}

impl FromStr for Mainboard {
    type Err = Box<dyn Error>;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let height = s.lines().count();
        let width = s.lines().next().unwrap().len();
        let grid = s
            .lines()
            .flat_map(str::bytes)
            .map(Tile::try_from)
            .collect::<Result<_, _>>()?;

        Ok(Self(Grid::new(height, width, grid).unwrap()))
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = std::fs::read_to_string(INPUT)?;
    let mut mainboard = input.parse::<Mainboard>()?;

    println!(
        "First answer: {}",
        mainboard.deduce_shapes().print_time()
    );

    /*
    let second_answer = find_location(&instructions, "X");
    println!("Second answer: {},{}", second_answer.0, second_answer.1);
    */

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::Mainboard;

    const TEST1: &str = "\
        F-7\n\
        |#|\n\
        L-J\
    ";

    const TEST2: &str = "\
        ...#..\n\
        ......\n\
        F...F.\n\
        L..7..\n\
        ......\n\
        ...#..\
    ";

    const TEST3: &str = "\
        ..........\n\
        .|.F..|...\n\
        ..|....-..\n\
        ...L.F-..J\n\
        L...#...-.\n\
        .....-...|\n\
        ..7#L..|..\n\
        |.........\n\
        ..||..-.-.\n\
        ..........\
    ";

    #[test]
    fn test_printing_time() {
        let grid = TEST1.parse::<Mainboard>().unwrap();
        assert_eq!(grid.print_time(), 50104);
    }

    #[test]
    fn test_part1() {
        let mut grid = TEST2.parse::<Mainboard>().unwrap();
        assert_eq!(grid.deduce_shapes().print_time(), 290521);

        let mut grid = TEST3.parse::<Mainboard>().unwrap();
        assert_eq!(grid.deduce_shapes().print_time(), 1853455);
    }
}
