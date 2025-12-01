use std::fs;

use color_eyre::eyre::{Result, eyre};

#[derive(Clone, Copy, Debug)]
enum Instruction {
    Left(u64),
    Right(u64),
}

impl Instruction {
    fn execute(self, input: u64) -> u64 {
        match self {
            Instruction::Left(amount) => (input + (100 - (amount % 100))) % 100,
            Instruction::Right(amount) => (input + amount) % 100,
        }
    }

    fn execute2(self, input: u64) -> (u64, u64) {
        match self {
            Instruction::Left(amount) => {
                let s = if input == 0 { 0 } else { 1 };
                let c = if amount == input {
                    s
                } else if amount < input {
                    0
                } else {
                    s + ((amount - input) / 100)
                };

                ((input + (100 - (amount % 100))) % 100, c)
            }
            Instruction::Right(amount) => {
                let c = (input + amount) / 100;
                ((input + amount) % 100, c)
            }
        }
    }
}

fn parse(input: &str) -> Result<Vec<Instruction>> {
    input.lines().map(parse_instruction).collect()
}

fn parse_instruction(input: &str) -> Result<Instruction> {
    let mut it = input.chars();

    let kind = it.next().ok_or_else(|| eyre!("no data in '{input}'"))?;

    match kind {
        'L' => Ok(Instruction::Left(it.collect::<String>().parse()?)),
        'R' => Ok(Instruction::Right(it.collect::<String>().parse()?)),
        _ => Err(eyre!("Could not parse kind '{kind}'")),
    }
}

pub fn run1() -> Result<u64> {
    let data = fs::read_to_string("data/day1.txt").unwrap();
    let instructions = parse(&data)?;

    let mut zeros = 0;
    let mut current = 50;
    // println!("{current}");
    for i in instructions {
        current = i.execute(current);
        // println!("{current}");
        if current == 0 {
            zeros += 1;
        }
    }

    Ok(zeros)
}

pub fn run2() -> Result<u64> {
    let data = fs::read_to_string("data/day1.txt").unwrap();
    let instructions = parse(&data)?;

    let mut zeros = 0;
    let mut current = 50;
    for i in instructions {
        let (new_current, amount) = i.execute2(current);
        zeros += amount;
        current = new_current;
    }

    Ok(zeros)
}
