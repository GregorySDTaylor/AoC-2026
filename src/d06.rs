use std::{
    collections::{HashMap, HashSet},
    num::ParseIntError,
    str::FromStr,
};

use crate::inputs::read_input_file;

pub fn p1() -> Result<String, String> {
    let input = read_input_file("d06p1_input.txt")?;
    let trimmed_input = input.trim();
    middle_light(trimmed_input).map(|id| id.to_string())
}

// assumes a well-formed square grid with an odd size for a single center light
fn middle_light(input: &str) -> Result<usize, String> {
    let grid = build_grid(input)?;
    let mut frontier: Vec<usize> = grid
        .iter()
        .filter(|(_, connected)| connected.len() < 4)
        .map(|(&id, _)| id)
        .collect();
    let mut seen: HashSet<usize> = frontier.iter().copied().collect();
    while frontier.len() > 1 {
        let mut next_frontier: Vec<usize> = Vec::new();
        for id in frontier {
            for &connected in grid.get(&id).ok_or_else(|| "key not found".to_string())? {
                if seen.insert(connected) {
                    next_frontier.push(connected);
                }
            }
        }
        frontier = next_frontier;
    }
    frontier
        .into_iter()
        .next()
        .ok_or_else(|| "no unique center found".to_string())
}

struct Instruction {
    light_id: usize,
    connected_lights: HashSet<usize>,
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (id_str, connected_strs) = s
            .split_once('-')
            .ok_or_else(|| "missing dash delimiter".to_string())?;
        let light_id = id_str.parse::<usize>().map_err(|err| err.to_string())?;
        let connected_lights = connected_strs
            .split(',')
            .map(|connected_str| connected_str.parse::<usize>())
            .collect::<Result<HashSet<usize>, ParseIntError>>()
            .map_err(|err| err.to_string())?;
        Ok(Self {
            light_id,
            connected_lights,
        })
    }
}

type Grid = HashMap<usize, HashSet<usize>>;

fn build_grid(input: &str) -> Result<Grid, String> {
    input
        .lines()
        .enumerate()
        .try_fold(Grid::new(), |mut grid: Grid, (index, line)| {
            let instruction = line
                .parse::<Instruction>()
                .map_err(|err| format!("{err} on line {}", index + 1))?;
            let id_entry = grid.entry(instruction.light_id).or_default();
            id_entry.extend(&instruction.connected_lights);
            for connected_id in instruction.connected_lights {
                let connected_entry = grid.entry(connected_id).or_default();
                connected_entry.insert(instruction.light_id);
            }
            Ok(grid)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_example_01() {
        assert_eq!(
            Ok(6),
            middle_light(
                r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#
            )
        )
    }
}
