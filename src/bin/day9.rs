use advent_of_code_2026::grid::{Direction, Grid, Position};
use std::collections::HashSet;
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

    fn connections(&self) -> Option<[Direction; 2]> {
        match self {
            Tile::Obstruction => None,
            Tile::DamagedTrace => None,
            Tile::VerticalTrace => Some([Direction::Up, Direction::Down]),
            Tile::HorizontalTrace => Some([Direction::Left, Direction::Right]),
            Tile::DownRightTrace => Some([Direction::Down, Direction::Right]),
            Tile::DownLeftTrace => Some([Direction::Down, Direction::Left]),
            Tile::UpRightTrace => Some([Direction::Up, Direction::Right]),
            Tile::UpLeftTrace => Some([Direction::Up, Direction::Left]),
        }
    }

    fn change_direction(&self, direction: Direction) -> Option<Direction> {
        match (self, direction) {
            (Tile::VerticalTrace, Direction::Up | Direction::Down) => Some(direction),
            (Tile::HorizontalTrace, Direction::Left | Direction::Right) => Some(direction),
            (Tile::DownRightTrace, Direction::Up) => Some(Direction::Right),
            (Tile::DownRightTrace, Direction::Left) => Some(Direction::Down),
            (Tile::DownLeftTrace, Direction::Up) => Some(Direction::Left),
            (Tile::DownLeftTrace, Direction::Right) => Some(Direction::Down),
            (Tile::UpRightTrace, Direction::Down) => Some(Direction::Right),
            (Tile::UpRightTrace, Direction::Left) => Some(Direction::Up),
            (Tile::UpLeftTrace, Direction::Down) => Some(Direction::Left),
            (Tile::UpLeftTrace, Direction::Right) => Some(Direction::Up),
            _ => None,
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

    fn possible_tiles(&self, position: Position) -> Vec<Tile> {
        // Return possible tiles for this position.
        // Left, Right, Up, Down tiles. Check a possible connection (treat outside the
        // grid the same as an obstruction), with 3 possibilities:
        //  - Some(true): we know there is a connection.
        //  - Some(false): there might be a connection (damaged), unknown.
        //  - None: there cannot be a connection (obstruction, outside the grid or tile).
        let left = (position + Direction::Left)
            .and_then(|p| self.0.get(p))
            .and_then(|&t| match t {
                Tile::UpRightTrace | Tile::DownRightTrace | Tile::HorizontalTrace => Some(true),
                Tile::DamagedTrace => Some(false),
                _ => None,
            });
        let right = (position + Direction::Right)
            .and_then(|p| self.0.get(p))
            .and_then(|&t| match t {
                Tile::UpLeftTrace | Tile::DownLeftTrace | Tile::HorizontalTrace => Some(true),
                Tile::DamagedTrace => Some(false),
                _ => None,
            });
        let up = (position + Direction::Up)
            .and_then(|p| self.0.get(p))
            .and_then(|&t| match t {
                Tile::DownRightTrace | Tile::DownLeftTrace | Tile::VerticalTrace => Some(true),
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
        match (left, right, up, down) {
            (Some(true), Some(true), Some(true), Some(true)) => vec![],
            (Some(true), Some(true), Some(true), Some(false)) => vec![],
            (Some(true), Some(true), Some(true), None) => vec![],
            (Some(true), Some(true), Some(false), Some(true)) => vec![],
            (Some(true), Some(true), Some(false), Some(false)) => vec![Tile::HorizontalTrace],
            (Some(true), Some(true), Some(false), None) => vec![Tile::HorizontalTrace],
            (Some(true), Some(true), None, Some(true)) => vec![],
            (Some(true), Some(true), None, Some(false)) => vec![Tile::HorizontalTrace],
            (Some(true), Some(true), None, None) => vec![Tile::HorizontalTrace],
            (Some(true), Some(false), Some(true), Some(true)) => vec![],
            (Some(true), Some(false), Some(true), Some(false)) => vec![Tile::UpLeftTrace],
            (Some(true), Some(false), Some(true), None) => vec![Tile::UpLeftTrace],
            (Some(true), Some(false), Some(false), Some(true)) => vec![Tile::DownLeftTrace],
            (Some(true), Some(false), Some(false), Some(false)) => vec![
                Tile::HorizontalTrace,
                Tile::UpLeftTrace,
                Tile::DownLeftTrace,
            ],
            (Some(true), Some(false), Some(false), None) => {
                vec![Tile::HorizontalTrace, Tile::UpLeftTrace]
            }
            (Some(true), Some(false), None, Some(true)) => vec![Tile::DownLeftTrace],
            (Some(true), Some(false), None, Some(false)) => {
                vec![Tile::HorizontalTrace, Tile::DownLeftTrace]
            }
            (Some(true), Some(false), None, None) => vec![Tile::HorizontalTrace],
            (Some(true), None, Some(true), Some(true)) => vec![],
            (Some(true), None, Some(true), Some(false)) => vec![Tile::UpLeftTrace],
            (Some(true), None, Some(true), None) => vec![Tile::UpLeftTrace],
            (Some(true), None, Some(false), Some(true)) => vec![Tile::DownLeftTrace],
            (Some(true), None, Some(false), Some(false)) => {
                vec![Tile::UpLeftTrace, Tile::DownLeftTrace]
            }
            (Some(true), None, Some(false), None) => vec![Tile::UpLeftTrace],
            (Some(true), None, None, Some(true)) => vec![Tile::DownLeftTrace],
            (Some(true), None, None, Some(false)) => vec![Tile::DownLeftTrace],
            (Some(true), None, None, None) => vec![],
            (Some(false), Some(true), Some(true), Some(true)) => vec![],
            (Some(false), Some(true), Some(true), Some(false)) => vec![Tile::UpRightTrace],
            (Some(false), Some(true), Some(true), None) => vec![Tile::UpRightTrace],
            (Some(false), Some(true), Some(false), Some(true)) => vec![Tile::DownRightTrace],
            (Some(false), Some(true), Some(false), Some(false)) => vec![
                Tile::HorizontalTrace,
                Tile::UpRightTrace,
                Tile::DownRightTrace,
            ],
            (Some(false), Some(true), Some(false), None) => {
                vec![Tile::HorizontalTrace, Tile::UpRightTrace]
            }
            (Some(false), Some(true), None, Some(true)) => vec![Tile::DownRightTrace],
            (Some(false), Some(true), None, Some(false)) => {
                vec![Tile::HorizontalTrace, Tile::DownRightTrace]
            }
            (Some(false), Some(true), None, None) => vec![Tile::HorizontalTrace],
            (Some(false), Some(false), Some(true), Some(true)) => vec![Tile::VerticalTrace],
            (Some(false), Some(false), Some(true), Some(false)) => {
                vec![Tile::VerticalTrace, Tile::UpRightTrace, Tile::UpLeftTrace]
            }
            (Some(false), Some(false), Some(true), None) => {
                vec![Tile::UpRightTrace, Tile::UpLeftTrace]
            }
            (Some(false), Some(false), Some(false), Some(true)) => {
                vec![Tile::VerticalTrace, Tile::UpLeftTrace, Tile::DownLeftTrace]
            }
            (Some(false), Some(false), Some(false), Some(false)) => vec![
                Tile::VerticalTrace,
                Tile::HorizontalTrace,
                Tile::UpLeftTrace,
                Tile::DownLeftTrace,
                Tile::UpRightTrace,
                Tile::DownRightTrace,
            ],
            (Some(false), Some(false), Some(false), None) => {
                vec![Tile::HorizontalTrace, Tile::UpLeftTrace, Tile::UpRightTrace]
            }
            (Some(false), Some(false), None, Some(true)) => {
                vec![Tile::DownLeftTrace, Tile::DownRightTrace]
            }
            (Some(false), Some(false), None, Some(false)) => vec![
                Tile::HorizontalTrace,
                Tile::DownLeftTrace,
                Tile::DownRightTrace,
            ],
            (Some(false), Some(false), None, None) => vec![Tile::HorizontalTrace],
            (Some(false), None, Some(true), Some(true)) => vec![Tile::VerticalTrace],
            (Some(false), None, Some(true), Some(false)) => {
                vec![Tile::VerticalTrace, Tile::UpLeftTrace]
            }
            (Some(false), None, Some(true), None) => vec![Tile::UpLeftTrace],
            (Some(false), None, Some(false), Some(true)) => {
                vec![Tile::VerticalTrace, Tile::DownLeftTrace]
            }
            (Some(false), None, Some(false), Some(false)) => {
                vec![Tile::VerticalTrace, Tile::UpLeftTrace, Tile::DownLeftTrace]
            }
            (Some(false), None, Some(false), None) => vec![Tile::UpLeftTrace],
            (Some(false), None, None, Some(true)) => vec![Tile::DownLeftTrace],
            (Some(false), None, None, Some(false)) => vec![Tile::DownLeftTrace],
            (Some(false), None, None, None) => vec![],
            (None, Some(true), Some(true), Some(true)) => vec![],
            (None, Some(true), Some(true), Some(false)) => vec![Tile::UpRightTrace],
            (None, Some(true), Some(true), None) => vec![Tile::UpRightTrace],
            (None, Some(true), Some(false), Some(true)) => vec![Tile::DownRightTrace],
            (None, Some(true), Some(false), Some(false)) => {
                vec![Tile::UpRightTrace, Tile::DownRightTrace]
            }
            (None, Some(true), Some(false), None) => vec![Tile::UpRightTrace],
            (None, Some(true), None, Some(true)) => vec![Tile::DownRightTrace],
            (None, Some(true), None, Some(false)) => vec![Tile::DownRightTrace],
            (None, Some(true), None, None) => vec![],
            (None, Some(false), Some(true), Some(true)) => vec![Tile::VerticalTrace],
            (None, Some(false), Some(true), Some(false)) => {
                vec![Tile::VerticalTrace, Tile::UpRightTrace]
            }
            (None, Some(false), Some(true), None) => vec![Tile::UpRightTrace],
            (None, Some(false), Some(false), Some(true)) => {
                vec![Tile::VerticalTrace, Tile::DownRightTrace]
            }
            (None, Some(false), Some(false), Some(false)) => vec![
                Tile::VerticalTrace,
                Tile::UpRightTrace,
                Tile::DownRightTrace,
            ],
            (None, Some(false), Some(false), None) => vec![Tile::UpRightTrace],
            (None, Some(false), None, Some(true)) => vec![Tile::DownRightTrace],
            (None, Some(false), None, Some(false)) => vec![Tile::DownRightTrace],
            (None, Some(false), None, None) => vec![],
            (None, None, Some(true), Some(true)) => vec![Tile::VerticalTrace],
            (None, None, Some(true), Some(false)) => vec![Tile::VerticalTrace],
            (None, None, Some(true), None) => vec![],
            (None, None, Some(false), Some(true)) => vec![Tile::VerticalTrace],
            (None, None, Some(false), Some(false)) => vec![Tile::VerticalTrace],
            (None, None, Some(false), None) => vec![],
            (None, None, None, Some(true)) => vec![],
            (None, None, None, Some(false)) => vec![],
            (None, None, None, None) => vec![],
        }
    }

    fn fill_damaged_traces(&mut self) -> Result<&mut Self, ()> {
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

        // Keep updating the grid until we can't find a sure fit.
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
                let possibilities = self.possible_tiles(position);
                match possibilities.len() {
                    0 => Err(())?,
                    1 => changes.push((position, possibilities[0])),
                    _ => (),
                }
            }
        }

        Ok(self)
    }

    fn fill_damaged_traces_forward(&mut self) -> Result<&mut Self, ()> {
        // For Part 2, a DFS takes much too long. We will try to fill in more tiles by examining
        // whether the different possibilities create short loops or not.
        let total_tiles = self
            .0
            .iter()
            .filter(|(_, t)| **t != Tile::Obstruction)
            .count();
        let mut changes = true;

        while changes {
            self.fill_damaged_traces()?;
            changes = false;
            for position in self
                .0
                .iter()
                .filter_map(|(p, &t)| {
                    if t == Tile::DamagedTrace {
                        Some(p)
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
            {
                let remaining: Vec<Tile> = self
                    .possible_tiles(position)
                    .into_iter()
                    .filter(|&t| {
                        let mut board = self.clone();
                        *board.0.get_mut(position).unwrap() = t;
                        // Check if we create an impossible grid or a cycle that is too short.
                        board
                            .fill_damaged_traces()
                            .map(|b| b.find_loop().filter(|&size| size != total_tiles).is_none())
                            .unwrap_or(false)
                    })
                    .collect();
                if remaining.len() == 1 {
                    *self.0.get_mut(position).unwrap() = remaining[0];
                    changes = true;
                }
            }
        }

        Ok(self)
    }

    // Find any loop and return its length.
    fn find_loop(&self) -> Option<usize> {
        let mut to_visit = self
            .0
            .iter()
            .filter_map(|(p, t)| {
                if *t != Tile::Obstruction && *t != Tile::DamagedTrace {
                    Some(p)
                } else {
                    None
                }
            })
            .collect::<HashSet<_>>();
        while let Some(start) = to_visit.iter().next().copied() {
            let mut length = 0;
            let mut direction = self.0.get(start).unwrap().connections().unwrap()[0];
            let mut position = start;

            while to_visit.remove(&position) {
                length += 1;
                position = (position + direction).unwrap();
                direction = self
                    .0
                    .get(position)
                    .unwrap()
                    .change_direction(direction)
                    .unwrap_or(direction);
            }
            if position == start {
                return Some(length);
            }
        }

        None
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

impl std::fmt::Display for Mainboard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.rows().try_for_each(|row| {
            writeln!(
                f,
                "{}",
                row.map(|c| char::from(*c as u8)).collect::<String>()
            )
        })
    }
}

fn part2(mut mainboard: Mainboard) -> usize {
    // DFS.
    let total_tiles = mainboard
        .0
        .iter()
        .filter(|(_, t)| **t != Tile::Obstruction)
        .count();
    let _ = mainboard.fill_damaged_traces_forward();
    let mut to_visit = vec![(mainboard, (Position::new(0, 0), Direction::Down))];

    while let Some((board, (position, direction))) = to_visit.pop() {
        // Check if we can find loops; we should find one that covers all unobstructed traces.
        // If we do find a shorter one, prune this.
        if let Some(loop_length) = board.find_loop() {
            if loop_length == total_tiles {
                return board.print_time();
            } else {
                continue;
            }
        }

        let next_position = (position + direction).unwrap();
        match board.0.get(next_position).unwrap() {
            Tile::Obstruction => (),
            Tile::DamagedTrace => {
                // By construction, the tile we are on will yield Some(true), which constrains
                // the possible tiles. Try to fill in to avoid new damaged tiles (branches).
                for tile in board.possible_tiles(next_position) {
                    let mut new_board = board.clone();
                    *new_board.0.get_mut(next_position).unwrap() = tile;
                    // Try to fill in, pruning this if we create impossible grids.
                    if new_board.fill_damaged_traces_forward().is_ok() {
                        to_visit.push((new_board, (position, direction)));
                    }
                }
            }
            &tile => to_visit.push((
                board,
                (next_position, tile.change_direction(direction).unwrap()),
            )),
        }
    }

    unreachable!("grid can't be filled")
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = std::fs::read_to_string(INPUT)?;
    let mut mainboard = input.parse::<Mainboard>()?;

    println!(
        "First answer: {}",
        mainboard.fill_damaged_traces().unwrap().print_time()
    );
    println!("Second answer: {}", part2(mainboard));

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(grid.fill_damaged_traces().unwrap().print_time(), 290521);

        let mut grid = TEST3.parse::<Mainboard>().unwrap();
        assert_eq!(grid.fill_damaged_traces().unwrap().print_time(), 1853455);
    }

    #[test]
    fn test_part2() {
        let grid = TEST2.parse::<Mainboard>().unwrap();
        assert_eq!(part2(grid), 662985);

        let grid = TEST3.parse::<Mainboard>().unwrap();
        assert_eq!(part2(grid), 2663193);
    }
}
