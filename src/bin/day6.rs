use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};
use std::error::Error;
use std::str::FromStr;

const INPUT: &str = "./inputs/day6.txt";

type Light = u32;

#[derive(Debug, Clone, PartialEq, Eq)]
struct LightGrid(HashMap<Light, HashSet<Light>>);

impl LightGrid {
    fn distances(&self, start: Light) -> HashMap<Light, u32> {
        let mut distances = HashMap::from([(start, 0)]);
        let mut queue = VecDeque::from([(start, 0)]);

        while let Some((l, d)) = queue.pop_front() {
            for &m in self.0.get(&l).unwrap() {
                if let Entry::Vacant(e) = distances.entry(m) {
                    e.insert(d + 1);
                    queue.push_back((m, d + 1));
                }
            }
        }

        distances
    }

    fn middle_light(&self) -> Light {
        // We make some assumptions, such as there is only one centre light (meaning odd length
        // sides). That light will be equidistant to all four corners, which have only 2 edges.
        // We also know that, since the grid is square, we can estimate the maximum distance as
        // one less than the side length.
        let max_distance = self.0.len().isqrt() - 1;
        self.0
            .iter()
            .filter_map(|(k, v)| if v.len() == 2 { Some(*k) } else { None })
            // We only need 3 corners.
            .take(3)
            .fold(
                self.0.keys().copied().collect::<HashSet<Light>>(),
                |current, corner| {
                    let mut visited = HashSet::new();
                    let mut to_visit = VecDeque::from([(0, corner)]);
                    let mut correct_distance = HashSet::new();

                    while let Some((d, l)) = to_visit.pop_front() {
                        if visited.insert(l) {
                            if d == max_distance {
                                correct_distance.insert(l);
                            } else {
                                to_visit.extend(self.0[&l].iter().map(|&m| (d + 1, m)))
                            }
                        }
                    }
                    current.intersection(&correct_distance).copied().collect()
                },
            )
            .into_iter()
            .next()
            .unwrap()
    }

    fn get_coordinates(&self, initial: &[(Light, (u32, u32)); 3], light: Light) -> (u32, u32) {
        fn generate_positions(x: u32, y: u32, distance: u32) -> HashSet<(u32, u32)> {
            (0..=distance)
                .flat_map(move |dx| {
                    let dy = distance - dx;
                    [
                        x.checked_sub(dx)
                            .and_then(|x1| y.checked_sub(dy).map(|y1| (x1, y1))),
                        x.checked_sub(dx).map(|x1| (x1, y + dy)),
                        y.checked_sub(dy).map(|y1| (x + dx, y1)),
                        Some((x + dx, y + distance - dx)),
                    ]
                })
                .flatten()
                .collect()
        }

        // Triangulation does not work, as we are dealing with Manhattan distances, which form
        // diamonds, meaning lines can overlap.
        // First, generate all possible positions for every light from the initial points.
        let mut possible_positions: HashMap<Light, HashSet<(u32, u32)>> = initial
            .iter()
            .map(|(l, (x, y))| {
                self.distances(*l)
                    .into_iter()
                    .map(|(m, d)| (m, generate_positions(*x, *y, d)))
                    .collect::<HashMap<Light, HashSet<(u32, u32)>>>()
            })
            .reduce(|mut acc, h| {
                for (m, p) in h {
                    acc.entry(m).and_modify(|a| *a = &*a & &p);
                }
                acc
            })
            .unwrap();

        // Check if we have a single possible position for the target. Otherwise, find a new known
        // position, and use that one to further narrow the search.
        let mut visited = initial.iter().map(|(l, _)| *l).collect::<HashSet<_>>();
        while possible_positions.get(&light).unwrap().len() > 1 {
            let (l, p) = possible_positions
                .iter()
                .find(|(l, p)| p.len() == 1 && !visited.contains(l))
                .unwrap();
            visited.insert(*l);
            let &(x, y) = p.iter().next().unwrap();
            for (m, d) in self.distances(*l) {
                possible_positions
                    .entry(m)
                    .and_modify(|a| *a = &*a & &generate_positions(x, y, d));
            }
        }

        *possible_positions
            .get(&light)
            .unwrap()
            .iter()
            .next()
            .unwrap()
    }
}

impl FromStr for LightGrid {
    type Err = Box<dyn Error>;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut grid: HashMap<Light, HashSet<Light>> = HashMap::new();

        for line in s.lines() {
            let (left, right) = line.split_once('-').unwrap();
            let left = left.parse::<Light>()?;
            let right = right.trim().split(',').map(|l| l.parse());
            for r in right.flatten() {
                grid.entry(r).or_default().insert(left);
                grid.entry(left).or_default().insert(r);
            }
        }

        Ok(Self(grid))
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = std::fs::read_to_string(INPUT)?;
    let grid = LightGrid::from_str(&input)?;

    println!("First answer: {}", grid.middle_light());

    let second_answer = grid.get_coordinates(&[(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026);
    println!("Second answer: {}, {}", second_answer.0, second_answer.1);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST: &str = "\
        7-8\n\
        6-9,8\n\
        1-4,6\n\
        5-7,6,2\n\
        9-2,4\n\
        3-1\n\
        8-3\
    ";

    #[test]
    fn test_part1() {
        let grid = LightGrid::from_str(TEST).unwrap();
        assert_eq!(grid.middle_light(), 6);
    }

    #[test]
    fn test_part2() {
        const INITIAL: [(Light, (u32, u32)); 3] = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        let grid = LightGrid::from_str(TEST).unwrap();

        assert_eq!(grid.get_coordinates(&INITIAL, 7), (12, 22));
    }
}
