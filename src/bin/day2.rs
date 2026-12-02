use std::collections::BTreeMap;
use std::error::Error;

const INPUT: &str = "./inputs/day2.txt";
const NBR_WAYPOINT_COLOURS: u32 = 6;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
enum Waypoint {
    #[default]
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Waypoint {
    fn distance_to(self, other: Waypoint) -> u32 {
        if self == other {
            return NBR_WAYPOINT_COLOURS;
        }

        ((NBR_WAYPOINT_COLOURS + other as u32) - self as u32) % NBR_WAYPOINT_COLOURS
    }
}

impl TryFrom<u8> for Waypoint {
    type Error = &'static str;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            b'r' => Ok(Waypoint::Red),
            b'o' => Ok(Waypoint::Orange),
            b'y' => Ok(Waypoint::Yellow),
            b'g' => Ok(Waypoint::Green),
            b'b' => Ok(Waypoint::Blue),
            b'v' => Ok(Waypoint::Violet),
            _ => Err("invalid waypoint"),
        }
    }
}

type Waypoints = Vec<Waypoint>;

fn parse_input(s: &str) -> Result<Waypoints, Box<dyn Error>> {
    Ok(s.trim()
        .bytes()
        .map(Waypoint::try_from)
        .collect::<Result<Waypoints, _>>()?)
}

fn part1<W: AsRef<[Waypoint]>>(waypoints: W) -> u32 {
    // We can use windows, but don't forget the first step.
    let waypoints = waypoints.as_ref();
    Waypoint::default().distance_to(waypoints[0])
        + waypoints
            .windows(2)
            .map(|w| w[0].distance_to(w[1]))
            .sum::<u32>()
}

fn part2<W: AsRef<[Waypoint]>>(waypoints: W) -> u32 {
    // We can visit in decreasing order, except for red, our starting position.
    // Even simpler is counting, since we get six steps when the colours match.
    let mut counter =
        waypoints
            .as_ref()
            .iter()
            .fold(BTreeMap::<Waypoint, u32>::new(), |mut c, w| {
                *c.entry(*w).or_default() += 1;
                c
            });

    let mut current = Waypoint::default();
    // Take care of red waypoints first.
    let mut total = counter.remove(&current).unwrap_or_default() * NBR_WAYPOINT_COLOURS;

    while let Some((k, v)) = counter.pop_last() {
        // Go to the next one, then six steps each for the rest.
        total += current.distance_to(k);
        current = k;
        total += (v - 1) * NBR_WAYPOINT_COLOURS;
    }

    total
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = std::fs::read_to_string(INPUT)?;
    let waypoints = parse_input(&input)?;

    let part1 = part1(&waypoints);
    println!("First answer: {}", part1);

    let part2 = part2(&waypoints);
    println!("Second answer: {}", part2);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(parse_input("obbvb").unwrap()), 16);
        assert_eq!(part1(parse_input("roygbv").unwrap()), 11);
        assert_eq!(part1(parse_input("vbgyor").unwrap()), 30);
        assert_eq!(part1(parse_input("vvvvvv").unwrap()), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(parse_input("rybryb").unwrap()), 32);
        assert_eq!(part2(parse_input("vrvbvg").unwrap()), 33);
        assert_eq!(part2(parse_input("groovyyoyo").unwrap()), 55);
        assert_eq!(part2(parse_input("roygbvroygbvroygbv").unwrap()), 103);
    }
}
