use std::collections::BTreeSet;
use std::error::Error;
use std::str::FromStr;

const INPUT: &str = "./inputs/day3.txt";

struct Forest(BTreeSet<(usize, usize)>);

impl Forest {
    const TREE: u8 = b'#';

    fn nbr_straight_squares(&self) -> usize {
        // The set is ordered (y, x). So, for each tree, find those on the same row and to
        // the right. If the distance is d (x2 - x1), we can try to find trees at (y + d, x1) and
        // (y + d, x2) to form a square.
        self.0
            .iter()
            .enumerate()
            .map(|(idx, p)| {
                self.0
                    .iter()
                    .skip(idx + 1)
                    .take_while(|q| q.0 == p.0)
                    .filter(|q| {
                        let d = q.1 - p.1;
                        self.0.contains(&(p.0 + d, p.1)) && self.0.contains(&(q.0 + d, q.1))
                    })
                    .count()
            })
            .sum()
    }

    fn nbr_rotated_squares(&self) -> usize {
        // The set is ordered (y, x). We want to look at those trees that are to the right, as
        // well as below (but not straight below, as this would be caught by a tree on the same
        // row to the right).
        // If the distance is (dy = y2 - y1, dx = x2 - x1), we need to find trees at:
        //  - (y1 + dx, x1 - dy), and
        //  - (y2 + dx, x2 - dy).
        self.0
            .iter()
            .enumerate()
            .map(|(idx, &(y1, x1))| {
                self.0
                    .iter()
                    .skip(idx + 1)
                    .filter(|&&(y2, x2)| {
                        // No need to check whether q.0 >= p.0, as we skipped to the min y.
                        x2 > x1 && {
                            let dy = y2 - y1;
                            let dx = x2 - x1;

                            // x1 needs to be greater or equal, otherwise we overflow.
                            x1 >= dy
                                && self.0.contains(&(y1 + dx, x1 - dy))
                                && self.0.contains(&(y2 + dx, x2 - dy))
                        }
                    })
                    .count()
            })
            .sum()
    }
}

impl FromStr for Forest {
    type Err = Box<dyn Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trees = s
            .lines()
            .enumerate()
            .flat_map(|(y, line)| {
                line.trim().bytes().enumerate().filter_map(move |(x, c)| {
                    if c == Self::TREE { Some((y, x)) } else { None }
                })
            })
            .collect();

        Ok(Self(trees))
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = std::fs::read_to_string(INPUT)?;
    let forest = Forest::from_str(&input)?;

    println!("First answer: {}", forest.nbr_straight_squares());
    println!("Second answer: {}", forest.nbr_rotated_squares());

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST1: &str = "\
        #...#\n\
        .....\n\
        .....\n\
        .....\n\
        #...#\
    ";

    const TEST2: &str = "\
        .#..#\n\
        .....\n\
        .....\n\
        .#..#\n\
        .....\
    ";

    const TEST3: &str = "\
        .....\n\
        .....\n\
        .##..\n\
        .##..\n\
        .....\
    ";

    const TEST4: &str = "\
        #.###\n\
        .##.#\n\
        ##.##\n\
        .#.#.\n\
        .##.#\
    ";

    const TEST5: &str = "\
        #..#\n\
        .##.\n\
        .##.\n\
        #..#\
    ";

    const TEST6: &str = "\
        #...#\n\
        .....\n\
        ..#.#\n\
        .....\n\
        #.#.#\
    ";

    const TEST7: &str = "\
        #...#..\n\
        .......\n\
        ..#...#\n\
        .......\n\
        #...#..\n\
        .......\n\
        ..#...#\
    ";

    const TEST8: &str = "\
        .##..\n\
        .##.#\n\
        .....\n\
        #.##.\n\
        ..##.\
    ";

    const TEST9: &str = "\
        #.#.#\n\
        .....\n\
        #.#.#\n\
        .....\n\
        #.#.#\
    ";

    const TEST10: &str = "\
        #####\n\
        #####\n\
        #####\n\
        #####\n\
        #####\
    ";

    const TEST11: &str = "\
        .#...\n\
        ....#\n\
        .....\n\
        #....\n\
        ...#.\
    ";

    const TEST12: &str = "\
        ..#..\n\
        .....\n\
        #...#\n\
        .....\n\
        ..#..\
    ";

    const TEST13: &str = "\
        ....#..\n\
        .......\n\
        #......\n\
        .......\n\
        ......#\n\
        .......\n\
        ..#....\
    ";

    const TEST14: &str = "\
        #..#..#\n\
        .......\n\
        .......\n\
        #..#..#\n\
        .......\n\
        .......\n\
        #..#..#\
    ";

    const TEST15: &str = "\
        ..#....\n\
        ....#..\n\
        .#....#\n\
        ...#...\n\
        #....#.\n\
        ..#....\n\
        ....#..\
    ";

    const TEST16: &str = "\
        #######\n\
        #######\n\
        #######\n\
        #######\n\
        #######\n\
        #######\n\
        #######\
    ";

    #[test]
    fn test_part1() {
        assert_eq!(Forest::from_str(TEST1).unwrap().nbr_straight_squares(), 1);
        assert_eq!(Forest::from_str(TEST2).unwrap().nbr_straight_squares(), 1);
        assert_eq!(Forest::from_str(TEST3).unwrap().nbr_straight_squares(), 1);
        assert_eq!(Forest::from_str(TEST4).unwrap().nbr_straight_squares(), 1);
        assert_eq!(Forest::from_str(TEST5).unwrap().nbr_straight_squares(), 2);
        assert_eq!(Forest::from_str(TEST6).unwrap().nbr_straight_squares(), 2);
        assert_eq!(Forest::from_str(TEST7).unwrap().nbr_straight_squares(), 2);
        assert_eq!(Forest::from_str(TEST8).unwrap().nbr_straight_squares(), 2);
        assert_eq!(Forest::from_str(TEST9).unwrap().nbr_straight_squares(), 5);
        assert_eq!(Forest::from_str(TEST10).unwrap().nbr_straight_squares(), 30);
    }

    #[test]
    fn test_part2() {
        assert_eq!(Forest::from_str(TEST1).unwrap().nbr_rotated_squares(), 1);
        assert_eq!(Forest::from_str(TEST11).unwrap().nbr_rotated_squares(), 1);
        assert_eq!(Forest::from_str(TEST12).unwrap().nbr_rotated_squares(), 1);
        assert_eq!(Forest::from_str(TEST13).unwrap().nbr_rotated_squares(), 1);
        assert_eq!(Forest::from_str(TEST14).unwrap().nbr_rotated_squares(), 6);
        assert_eq!(Forest::from_str(TEST15).unwrap().nbr_rotated_squares(), 6);
        assert_eq!(Forest::from_str(TEST4).unwrap().nbr_rotated_squares(), 5);
        assert_eq!(Forest::from_str(TEST16).unwrap().nbr_rotated_squares(), 196);
    }
}
