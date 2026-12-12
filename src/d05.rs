use std::{collections::HashSet, str::FromStr};

use crate::{
    d05::Operation::{Append, Divide, Multiply},
    inputs::read_input_file,
};

pub fn p1() -> Result<String, String> {
    let input = read_input_file("d05p1_input.txt")?;
    let trimmed_input = input.trim();
    sum_of_reachable(trimmed_input).map(|sum| sum.to_string())
}

pub fn p2() -> Result<String, String> {
    let input = read_input_file("d05p1_input.txt")?;
    let trimmed_input = input.trim();
    sum_of_ever_reachable_under_4d(trimmed_input).map(|sum| sum.to_string())
}

fn sum_of_reachable(buttons_input: &str) -> Result<usize, String> {
    let brackets_removed = buttons_input.replace(['[', ']'], "");
    let operations = brackets_removed
        .split_whitespace()
        .map(Operation::from_str)
        .collect::<Result<Vec<Operation>, String>>()?;
    let mut reachable = HashSet::<usize>::new();
    reachable.insert(0);
    for _ in 0..3 {
        let mut next_reachable = reachable.clone();
        for val in reachable {
            for op in &operations {
                let next_val = op.calculate(&val)?;
                next_reachable.insert(next_val);
            }
        }
        reachable = next_reachable;
    }
    reachable.iter().try_fold(0, |acc: usize, val| {
        acc.checked_add(*val)
            .ok_or_else(|| "overflowed".to_string())
    })
}

fn sum_of_ever_reachable_under_4d(buttons_input: &str) -> Result<usize, String> {
    let brackets_removed = buttons_input.replace(['[', ']'], "");
    let operations = brackets_removed
        .split_whitespace()
        .map(Operation::from_str)
        .collect::<Result<Vec<Operation>, String>>()?;
    let mut reachable = HashSet::<usize>::new();
    reachable.insert(0);
    loop {
        let mut next_reachable = reachable.clone();
        for val in &reachable {
            for op in &operations {
                let next_val = op.calculate(val)?;
                if next_val < 10000 {
                    next_reachable.insert(next_val);
                }
            }
        }
        if reachable == next_reachable {
            return reachable.iter().try_fold(0, |acc: usize, val| {
                acc.checked_add(*val)
                    .ok_or_else(|| "overflowed".to_string())
            });
        } else {
            reachable = next_reachable;
        }
    }
}

enum Operation {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace {
        replace_this: usize,
        replace_with: usize,
    },
    Octal,
    Backspace,
}

impl FromStr for Operation {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some((op1str, op2str)) = s.split_once("->") {
            let replace_this = op1str.parse::<usize>().map_err(|err| err.to_string())?;
            let replace_with = op2str.parse::<usize>().map_err(|err| err.to_string())?;
            return Ok(Operation::Replace {
                replace_this,
                replace_with,
            });
        }
        if let Some(opstr) = s.strip_prefix('*') {
            let op = opstr.parse::<usize>().map_err(|err| err.to_string())?;
            return Ok(Multiply(op));
        }
        if let Some(opstr) = s.strip_prefix('/') {
            let op = opstr.parse::<usize>().map_err(|err| err.to_string())?;
            return Ok(Divide(op));
        }
        match s {
            "oct" => Ok(Operation::Octal),
            "bksp" => Ok(Operation::Backspace),
            _ => {
                let op = s.parse::<usize>().map_err(|err| err.to_string())?;
                Ok(Append(op))
            }
        }
    }
}

impl Operation {
    fn calculate(&self, val: &usize) -> Result<usize, String> {
        match self {
            Append(op) => {
                let valstr = val.to_string();
                let opstr = op.to_string();
                let combined = format!("{valstr}{opstr}");
                combined.parse::<usize>().map_err(|err| err.to_string())
            }
            Multiply(op) => val.checked_mul(*op).ok_or_else(|| "overflowed".to_string()),
            Divide(op) => val
                .checked_div(*op)
                .ok_or_else(|| "divided by 0".to_string()),
            Operation::Replace {
                replace_this,
                replace_with,
            } => {
                let valstr = val.to_string();
                let replace_this_str = replace_this.to_string();
                let replace_with_str = replace_with.to_string();
                let replaced = valstr.replace(&replace_this_str, &replace_with_str);
                replaced.parse::<usize>().map_err(|err| err.to_string())
            }
            Operation::Octal => format!("{val:o}")
                .parse::<usize>()
                .map_err(|err| err.to_string()),
            Operation::Backspace => Ok(val / 10),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_example_01() {
        assert_eq!(
            Ok(4268),
            sum_of_reachable("[9] [*9] [/2] [1->9] [oct] [bksp]")
        )
    }

    #[test]
    fn p2_example_01() {
        assert_eq!(
            Ok(35332647),
            sum_of_ever_reachable_under_4d("[9] [*9] [/2] [1->9] [oct] [bksp]")
        )
    }
}
