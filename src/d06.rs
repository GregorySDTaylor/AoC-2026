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

fn middle_light(grid_input: &str) -> Result<usize, String> {
    let grid = grid_input
        .lines()
        .map(|line| line.parse::<Instruction>())
        .try_fold(
            HashMap::new(),
            |mut map: HashMap<usize, HashSet<usize>>, instruction_result| {
                let instruction = instruction_result?;
                let id_entry = map.entry(instruction.light_id).or_default();
                id_entry.extend(&instruction.connected_lights);
                for connected_id in instruction.connected_lights {
                    let connected_entry = map.entry(connected_id).or_default();
                    connected_entry.insert(instruction.light_id);
                }
                Ok::<HashMap<usize, HashSet<usize>>, String>(map)
            },
        )?;
    let mut frontier: HashSet<&usize> = grid
        .iter()
        .filter(|adjacencies| adjacencies.1.len() < 4)
        .map(|adjacencies| adjacencies.0)
        .collect();
    let mut seen = frontier.clone();
    while frontier.len() > 1 {
        let mut next_frontier: HashSet<&usize> = HashSet::new();
        for id in frontier {
            for connected in grid.get(id).ok_or_else(|| "key not found".to_string())? {
                if !seen.contains(connected) {
                    next_frontier.insert(connected);
                    seen.insert(connected);
                }
            }
        }
        frontier = next_frontier;
    }
    frontier
        .into_iter()
        .next()
        .copied()
        .ok_or_else(|| "no unique center found".to_string())
}

struct Instruction {
    light_id: usize,
    connected_lights: HashSet<usize>,
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some((id_str, connected_strs)) = s.split_once('-') {
            let light_id = id_str.parse::<usize>().map_err(|err| err.to_string())?;
            let connected_lights = connected_strs
                .split(',')
                .map(|connected_str| connected_str.parse::<usize>())
                .collect::<Result<HashSet<usize>, ParseIntError>>()
                .map_err(|err| err.to_string())?;
            return Ok(Instruction {
                light_id,
                connected_lights,
            });
        };
        Err("missing dash delimiter".to_string())
    }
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
