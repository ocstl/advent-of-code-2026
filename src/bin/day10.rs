use advent_of_code_2026::grid::{Direction, Grid, Position};
use std::collections::{HashSet, VecDeque};
use std::error::Error;
use std::str::FromStr;

const INPUT: &str = "./inputs/day10.txt";
const ROBOT: u8 = b'@';
const DIRECTIONS: [Direction; 4] = [
    Direction::Up,
    Direction::Down,
    Direction::Left,
    Direction::Right,
];

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
enum Tile {
    Path = b'.',
    #[default]
    Crystal = b'#',
    Shelter = b'S',
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Region {
    grid: Grid<Tile>,
    robots: Vec<Position>,
}

impl Region {
    fn unsafe_robots(&self) -> impl Iterator<Item = usize> {
        self.robots.iter().enumerate().filter_map(|(id, p)| {
            if self.grid.get(*p) != Some(&Tile::Shelter) {
                Some(id)
            } else {
                None
            }
        })
    }

    fn possible_moves(&self, robot: usize) -> impl Iterator<Item = Direction> + '_ {
        DIRECTIONS
            .iter()
            .filter(move |d| {
                self.robots
                    .get(robot)
                    .and_then(|&p| p + **d)
                    .and_then(|p| self.grid.get(p))
                    != Some(&Tile::Crystal)
            })
            .copied()
    }

    fn shortest_single_paths(&self) -> impl Iterator<Item = Vec<Direction>> {
        self.robots.iter().map(|&robot| {
            let mut to_visit = VecDeque::new();
            let mut visited = HashSet::new();
            to_visit.push_back((robot, Vec::new()));

            while let Some((robot, path)) = to_visit.pop_front() {
                if self.grid.get(robot) == Some(&Tile::Shelter) {
                    return path;
                }

                to_visit.extend(DIRECTIONS.iter().filter_map(|d| {
                    (robot + *d)
                        .filter(|p| visited.insert(*p) && self.grid.get(*p) != Some(&Tile::Crystal))
                        .map(|p| {
                            let mut path = path.clone();
                            path.push(*d);
                            (p, path)
                        })
                }));
            }
            unreachable!("can't find path")
        })
    }

    fn move_robot(&mut self, robot: usize, direction: Direction) -> Option<&mut Self> {
        if let Some(p) = self.robots.get_mut(robot) {
            if let Some(new_position) = *p + direction {
                *p = new_position;
                Some(self)
            } else {
                None
            }
        } else {
            None
        }
    }
}

impl FromStr for Region {
    type Err = Box<dyn Error>;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let height = s.lines().count();
        let width = s.lines().next().unwrap().chars().count();
        let mut robots = Vec::new();
        let mut tiles = Vec::new();

        for (y, line) in s.lines().enumerate() {
            for (x, c) in line.bytes().enumerate() {
                match c {
                    b'.' => tiles.push(Tile::Path),
                    b'#' => tiles.push(Tile::Crystal),
                    b'S' => tiles.push(Tile::Shelter),
                    ROBOT => {
                        robots.push(Position::new(x, y));
                        tiles.push(Tile::Path);
                    }
                    _ => Err("invalid character")?,
                }
            }
        }
        let grid = Grid::new(height, width, tiles).unwrap();

        Ok(Self { grid, robots })
    }
}

fn part1(regions: &[Region]) -> usize {
    regions
        .iter()
        .map(|region| {
            region
                .shortest_single_paths()
                .map(|path| path.len())
                .sum::<usize>()
        })
        .product()
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = std::fs::read_to_string(INPUT)?;
    let regions = input
        .trim()
        .split("\n\n")
        .map(Region::from_str)
        .collect::<Result<Vec<_>, _>>()?;

    println!("First answer: {}", part1(&regions));
    // println!("Second answer: {}", part2(mainboard));

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGION1: &str = "\
        ###################\n\
        #@#...#@....#@....#\n\
        #.#.#.#.###.#.#####\n\
        #...#.#.#.#.#.#...#\n\
        #.#####.#.#.#.#.#.#\n\
        #....S#...#S#...#S#\n\
        ###################\
    ";

    const REGION2: &str = "\
        #########################\n\
        #@..#.#@....#@..#.#@....#\n\
        #.###.#.#####.#.#.#####.#\n\
        #.....#.#...#.#.#.#.#...#\n\
        #####.#.#.###.###.#.#.###\n\
        #....S#....S#....S#....S#\n\
        #########################\
    ";

    const REGION3: &str = "\
        #########################\n\
        #@..#...#@....#.#@......#\n\
        #.#.#.#.#.#####.#.#.#####\n\
        #.#...#.#.#.....#.#.....#\n\
        #.#######.#.###.#.#####.#\n\
        #...#...#.#...#.#.#...#.#\n\
        #.#.#.###.###.#.#.###.#.#\n\
        #.#....S#.....#S#...#..S#\n\
        #########################\
    ";

    #[test]
    fn test_part1() {
        let region1 = Region::from_str(REGION1).unwrap();
        let path_lens = region1
            .shortest_single_paths()
            .map(|p| p.len())
            .sum::<usize>();
        assert_eq!(28, path_lens);

        let region2 = Region::from_str(REGION2).unwrap();
        let path_lens = region2
            .shortest_single_paths()
            .map(|p| p.len())
            .sum::<usize>();
        assert_eq!(36, path_lens);

        let region3 = Region::from_str(REGION3).unwrap();
        let path_lens = region3
            .shortest_single_paths()
            .map(|p| p.len())
            .sum::<usize>();
        assert_eq!(48, path_lens);
    }
}
