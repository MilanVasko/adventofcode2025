// TODO: refactor

use color_eyre::eyre::{Context, Result, eyre};
use std::fs;

#[derive(Clone, Copy, Debug)]
struct Range {
    from: u64,
    to: u64,
}

impl Range {
    fn find_invalid_patterns(&self) -> Vec<u64> {
        (self.from..=self.to)
            .filter(|it| is_number_invalid(*it))
            .collect()
    }

    fn find_invalid_patterns2(&self) -> Vec<u64> {
        (self.from..=self.to)
            .filter(|it| is_number_invalid2(*it))
            .collect()
    }
}

fn is_number_invalid(input: u64) -> bool {
    let digits = input.ilog10() + 1;
    digits.is_multiple_of(2) && calculate_score(input, digits / 2) == 2
}

fn is_number_invalid2(input: u64) -> bool {
    let digits = input.ilog10() + 1;
    let groups = groups_to_try2(digits);

    for group in groups.iter() {
        let score = calculate_score(input, *group);
        if score >= 2 && score == digits / group {
            return true;
        }
    }

    false
}

fn calculate_score(input: u64, group: u32) -> u32 {
    let m = 10u64.pow(group);

    let mut score = 1;
    let pattern = input % m;

    let mut left = input / m;
    while left > 0 {
        let current = left % m;
        if pattern == current {
            score += 1;
        }
        left /= m;
    }

    score
}

fn groups_to_try2(digits: u32) -> Vec<u32> {
    match digits {
        1 => vec![1],
        2 => vec![1, 2],
        3 => vec![1],
        4 => vec![1, 2],
        5 => vec![1],
        6 => vec![1, 2, 3],
        7 => vec![1],
        8 => vec![1, 2, 4],
        9 => vec![1, 3],
        10 => vec![1, 2, 5],
        _ => unimplemented!("for {digits} digits"),
    }
}

fn parse(input: &str) -> Result<Vec<Range>> {
    let parts = input.split(',');
    parts.map(parse_range).collect()
}

fn parse_range(input: &str) -> Result<Range> {
    let mut parts = input.split('-');

    let from = parts.next().ok_or(eyre!("Expected 'from' part"))?.trim();
    let from = from
        .parse()
        .wrap_err_with(|| format!("Could not parse 'from' part ({from:?}) into a number"))?;

    let to = parts.next().ok_or(eyre!("Expected 'to' part"))?.trim();
    let to = to
        .parse()
        .wrap_err_with(|| format!("Could not parse 'to' part ({to:?}) into a number"))?;

    if parts.next().is_some() {
        return Err(eyre!("Invalid number of parts for a range"));
    }

    Ok(Range { from, to })
}

pub fn run1() -> Result<u64> {
    let input = fs::read_to_string("data/day2.txt")?;
    let ranges = parse(&input)?;

    Ok(ranges.iter().flat_map(Range::find_invalid_patterns).sum())
}

pub fn run2() -> Result<u64> {
    let input = fs::read_to_string("data/day2.txt")?;
    let ranges = parse(&input)?;

    Ok(ranges.iter().flat_map(Range::find_invalid_patterns2).sum())
}
