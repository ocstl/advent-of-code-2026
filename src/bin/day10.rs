use advent_of_code_2026::grid::{Direction, Grid, Position};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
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
    fn shortest_single_paths(&self) -> impl Iterator<Item = usize> {
        self.robots.iter().map(|&robot| {
            let mut to_visit = VecDeque::new();
            let mut visited = HashSet::new();
            to_visit.push_back((robot, 0_usize));

            while let Some((robot, path_len)) = to_visit.pop_front() {
                if self.grid.get(robot) == Some(&Tile::Shelter) {
                    return path_len;
                }

                to_visit.extend(DIRECTIONS.iter().filter_map(|d| {
                    let new_position = (robot + *d).unwrap();
                    if visited.insert(new_position)
                        && self.grid.get(new_position) != Some(&Tile::Crystal)
                    {
                        Some((new_position, path_len + 1))
                    } else {
                        None
                    }
                }));
            }
            unreachable!();
        })
    }

    fn distances_from_shelter(&self) -> HashMap<Position, usize> {
        // Generate the shortest distance to a shelter for every reachable position.
        let mut distances: HashMap<Position, usize> = HashMap::new();
        let mut queue = VecDeque::new();
        queue.extend(self.grid.iter().filter_map(|(p, t)| {
            if t == &Tile::Shelter {
                Some((p, 0))
            } else {
                None
            }
        }));

        while let Some((position, distance)) = queue.pop_front() {
            queue.extend(DIRECTIONS.iter().filter_map(|d| {
                let new_position = (position + *d).unwrap();
                if !distances.contains_key(&new_position)
                    && self.grid.get(new_position) != Some(&Tile::Crystal)
                {
                    distances.insert(new_position, distance + 1);
                    Some((new_position, distance + 1))
                } else {
                    None
                }
            }))
        }

        distances
    }

    fn shortest_common_path(&self) -> usize {
        // Naive BFS does not work as well here. We can use A* instead.
        // We can use BFS to find the robot furthest away from its shelter, and combine that with
        // the current number of accumulated steps; the remaining cannot be shorter than that.
        // Precompute the distances to a shelter; recursion overflows the stack.
        let shelter_distance = self.distances_from_shelter();
        let max_shelter_distance = |robots: &[Position]| -> usize {
            robots
                .iter()
                .map(|robot| *shelter_distance.get(robot).unwrap())
                .max()
                .unwrap()
        };

        let mut to_visit = BinaryHeap::new();
        let mut visited = HashSet::new();
        visited.insert(self.robots.clone());

        // Include the current path length when choosing the next possibility. Otherwise, we
        // run the risk of an off-by-one error.
        to_visit.push((
            Reverse((max_shelter_distance(&self.robots), 0)),
            self.robots.clone(),
        ));

        while let Some((Reverse((_, path_len)), robots)) = to_visit.pop() {
            if robots
                .iter()
                .all(|robot| self.grid.get(*robot) == Some(&Tile::Shelter))
            {
                return path_len;
            }

            to_visit.extend(DIRECTIONS.iter().filter_map(|d| {
                let new_positions: Vec<Position> = robots
                    .iter()
                    .map(|robot| self.move_robot(*robot, *d))
                    .collect();
                if visited.insert(new_positions.clone()) {
                    Some((
                        Reverse((
                            max_shelter_distance(&new_positions) + path_len + 1,
                            path_len + 1,
                        )),
                        new_positions,
                    ))
                } else {
                    None
                }
            }));
        }

        unreachable!();
    }

    fn move_robot(&self, robot: Position, direction: Direction) -> Position {
        let new_position = (robot + direction).unwrap();
        if self.grid.get(new_position) == Some(&Tile::Crystal) {
            robot
        } else {
            new_position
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
        .map(|region| region.shortest_single_paths().sum::<usize>())
        .product()
}

fn part2(regions: &[Region]) -> usize {
    regions
        .iter()
        .map(|region| region.shortest_common_path())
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
    println!("Second answer: {}", part2(&regions));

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
        let path_lens = region1.shortest_single_paths().sum::<usize>();
        assert_eq!(28, path_lens);

        let region2 = Region::from_str(REGION2).unwrap();
        let path_lens = region2.shortest_single_paths().sum::<usize>();
        assert_eq!(36, path_lens);

        let region3 = Region::from_str(REGION3).unwrap();
        let path_lens = region3.shortest_single_paths().sum::<usize>();
        assert_eq!(48, path_lens);
    }

    #[test]
    fn test_part2() {
        let region1 = Region::from_str(REGION1).unwrap();
        let result = region1.shortest_common_path();
        assert_eq!(21, result);

        let region2 = Region::from_str(REGION2).unwrap();
        let result = region2.shortest_common_path();
        assert_eq!(16, result);

        let region3 = Region::from_str(REGION3).unwrap();
        let result = region3.shortest_common_path();
        assert_eq!(34, result);
    }
}

/*
Region 1
DDDDRRRR
RRRRDDDD
DDDDRRUURRDD

RRRRDLLLLDDDDRRUURRDD

Region 2
DDRRRRDD
DDDDRRRR
DDDDRRRR
RRRRDDLLDDRR

DDRRRRDDLLDRDRRR

Region 3
DDDDRRDDRRRR
DDDDDDRRRRUULLUURRRRDDDD
RRDDRRRRDDDD

RRRLDLLDDDDRRDDRRRRUULLLUURRRRDDDD
 */
