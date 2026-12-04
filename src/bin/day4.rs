use itertools::Itertools;
use std::error::Error;
use std::str::FromStr;

const INPUT: &str = "./inputs/day4.txt";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Wildcard,
}

impl TryFrom<u8> for Colour {
    type Error = &'static str;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            b'r' => Ok(Colour::Red),
            b'o' => Ok(Colour::Orange),
            b'y' => Ok(Colour::Yellow),
            b'g' => Ok(Colour::Green),
            b'b' => Ok(Colour::Blue),
            b'v' => Ok(Colour::Violet),
            b'?' => Ok(Colour::Wildcard),
            _ => Err("invalid colour"),
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
struct Barcode(Vec<Colour>);

impl Barcode {
    fn repeating_instruction_length(&self) -> usize {
        // For each possible substring length, check that all colours are the same (ignoring
        // wildcards). If we cannot find a substring length, the whole string length is needed.
        (1..self.0.len())
            .find(|&l| {
                (0..l).all(|m| {
                    self.0
                        .iter()
                        .skip(m)
                        .step_by(l)
                        .filter(|c| **c != Colour::Wildcard)
                        .all_equal()
                })
            })
            .unwrap_or(self.0.len())
    }
}

impl FromStr for Barcode {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            s.trim()
                .bytes()
                .map(Colour::try_from)
                .collect::<Result<Vec<_>, _>>()?,
        ))
    }
}

impl std::ops::Add<&Self> for Barcode {
    type Output = Barcode;

    fn add(self, rhs: &Self) -> Self::Output {
        Barcode(self.0.into_iter().chain(rhs.0.iter().copied()).collect())
    }
}

fn part1<B: AsRef<[Barcode]>>(barcodes: B) -> usize {
    barcodes
        .as_ref()
        .iter()
        .map(|b| b.repeating_instruction_length())
        .sum()
}

fn part2<B: AsRef<[Barcode]>>(barcodes: B) -> usize {
    barcodes
        .as_ref()
        .iter()
        .fold(Barcode::default(), |acc, b| acc + b)
        .repeating_instruction_length()
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = std::fs::read_to_string(INPUT)?;
    let barcodes = input
        .lines()
        .map(Barcode::from_str)
        .collect::<Result<Vec<_>, _>>()?;

    println!("First answer: {}", part1(&barcodes));
    println!("Second answer: {}", part2(&barcodes));

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST1: &str = "rgbrgbrgbr";
    const TEST2: &str = "?rv";
    const TEST3: &str = "o??v???y";
    const TEST4: &str = "??bg?v??";
    const TEST5: &str = "??b?????";
    const TEST6: &str = "???";

    #[test]
    fn test_part1() {
        assert_eq!(
            Barcode::from_str(TEST1)
                .unwrap()
                .repeating_instruction_length(),
            3
        );
        assert_eq!(
            Barcode::from_str(TEST2)
                .unwrap()
                .repeating_instruction_length(),
            2
        );
        assert_eq!(
            Barcode::from_str(TEST3)
                .unwrap()
                .repeating_instruction_length(),
            5
        );
        assert_eq!(
            Barcode::from_str(TEST4)
                .unwrap()
                .repeating_instruction_length(),
            4
        );
        assert_eq!(
            Barcode::from_str(TEST5)
                .unwrap()
                .repeating_instruction_length(),
            1
        );
        assert_eq!(
            Barcode::from_str(TEST6)
                .unwrap()
                .repeating_instruction_length(),
            1
        );
    }

    #[test]
    fn test_part2() {
        const TEST: &str = "\
        rro??\n\
        ?g\n\
        ?g???\n\
        ??r?????\n\
        ??g?\n\
        ??\n\
        yy?v?o\n\
        ???v\n\
        b?g??\n\
        ?y??v?or\n\
        ????r?o\n\
        ??\n\
        ?????\n\
        ?r??v?r\
        ";

        let barcodes = TEST
            .trim()
            .lines()
            .map(Barcode::from_str)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();

        assert_eq!(part2(&barcodes), 16)
    }
}
