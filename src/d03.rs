use std::cmp::min;

use crate::inputs::read_input_file;

pub fn p1() -> Result<String, String> {
    let input = read_input_file("d03p1_input.txt")?;
    let forest = input.trim();
    count_squares(forest).map(|count| count.to_string())
}

pub fn p2() -> Result<String, String> {
    let input = read_input_file("d03p1_input.txt")?;
    let forest = input.trim();
    count_squares_with_rotation(forest).map(|count| count.to_string())
}

enum Cell {
    Tree,
    Empty,
}

impl Cell {
    fn is_empty(&self) -> bool {
        match self {
            Cell::Tree => false,
            Cell::Empty => true,
        }
    }
}

impl TryFrom<char> for Cell {
    type Error = String;

    fn try_from(value: char) -> Result<Self, String> {
        match value {
            '#' => Ok(Cell::Tree),
            '.' => Ok(Cell::Empty),
            _ => Err(format!("failed to parse {value}").to_string()),
        }
    }
}

fn count_squares(forest: &str) -> Result<usize, String> {
    let rows = forest
        .lines()
        .map(|line| {
            line.chars()
                .map(Cell::try_from)
                .collect::<Result<Vec<Cell>, String>>()
        })
        .collect::<Result<Vec<Vec<Cell>>, String>>()?;
    if rows.is_empty() {
        return Err("no forest to check".to_string());
    }
    let forest_height = rows.len();
    let mut square_count = 0;
    for y in 0..forest_height - 1 {
        let top_row = rows.get(y).ok_or_else(index_out_of_bounds)?;
        if top_row.is_empty() {
            return Err("no trees in the row to check".to_string());
        }
        let top_row_width = top_row.len();
        for x in 0..top_row_width - 1 {
            if top_row.get(x).ok_or_else(index_out_of_bounds)?.is_empty() {
                continue;
            }
            let max_possible_square_width = min(forest_height - y, top_row_width - x);
            for w in 1..max_possible_square_width {
                if top_row
                    .get(x + w)
                    .ok_or_else(index_out_of_bounds)?
                    .is_empty()
                {
                    continue;
                }
                let bottom_row = rows.get(y + w).ok_or_else(index_out_of_bounds)?;
                if bottom_row
                    .get(x)
                    .ok_or_else(index_out_of_bounds)?
                    .is_empty()
                    || bottom_row
                        .get(x + w)
                        .ok_or_else(index_out_of_bounds)?
                        .is_empty()
                {
                    continue;
                }
                square_count += 1;
            }
        }
    }
    Ok(square_count)
}

fn count_squares_with_rotation(forest: &str) -> Result<usize, String> {
    let rows = forest
        .lines()
        .map(|line| {
            line.chars()
                .map(Cell::try_from)
                .collect::<Result<Vec<Cell>, String>>()
        })
        .collect::<Result<Vec<Vec<Cell>>, String>>()?;
    if rows.is_empty() {
        return Err("no forest to check".to_string());
    }
    let forest_height = rows.len();
    let mut square_count = 0;
    for y in 0..forest_height - 1 {
        let top_row = rows.get(y).ok_or_else(index_out_of_bounds)?;
        if top_row.is_empty() {
            return Err("no trees in the row to check".to_string());
        }
        let top_row_width = top_row.len();
        for x in 0..top_row_width - 1 {
            if top_row.get(x).ok_or_else(index_out_of_bounds)?.is_empty() {
                continue;
            }
            let max_possible_rotation = x;
            for r in 0..=max_possible_rotation {
                let min_possible_square_width = r + 1;
                // let max_possible_square_width = min(forest_height - y, top_row_width - x);
                let max_possible_square_width = min(forest_height - y, top_row_width - x + r);
                for w in min_possible_square_width..max_possible_square_width {
                    if rows
                        .get(y + r)
                        .ok_or_else(index_out_of_bounds)?
                        .get(x + w - r)
                        .ok_or_else(index_out_of_bounds)?
                        .is_empty()
                    {
                        continue;
                    }
                    if rows
                        .get(y + w)
                        .ok_or_else(index_out_of_bounds)?
                        .get(x - r + w - r)
                        .ok_or_else(index_out_of_bounds)?
                        .is_empty()
                    {
                        continue;
                    }
                    if rows
                        .get(y + w - r)
                        .ok_or_else(index_out_of_bounds)?
                        .get(x - r)
                        .ok_or_else(index_out_of_bounds)?
                        .is_empty()
                    {
                        continue;
                    }
                    square_count += 1;
                }
            }
        }
    }
    Ok(square_count)
}

fn index_out_of_bounds() -> String {
    "index out of bounds".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_example_01() {
        assert_eq!(
            Ok(1),
            count_squares(
                r#"#...#
.....
.....
.....
#...#"#
            )
        )
    }

    #[test]
    fn p1_example_02() {
        assert_eq!(
            Ok(1),
            count_squares(
                r#".#..#
.....
.....
.#..#
....."#
            )
        )
    }

    #[test]
    fn p1_example_03() {
        assert_eq!(
            Ok(1),
            count_squares(
                r#".....
.....
.##..
.##..
....."#
            )
        )
    }

    #[test]
    fn p1_example_04() {
        assert_eq!(
            Ok(1),
            count_squares(
                r#"#.###
.##.#
##.##
.#.#.
.##.#"#
            )
        )
    }

    #[test]
    fn p1_example_05() {
        assert_eq!(
            Ok(2),
            count_squares(
                r#"#..#
.##.
.##.
#..#"#
            )
        )
    }

    #[test]
    fn p1_example_06() {
        assert_eq!(
            Ok(2),
            count_squares(
                r#"#...#
.....
..#.#
.....
#.#.#"#
            )
        )
    }

    #[test]
    fn p1_example_07() {
        assert_eq!(
            Ok(2),
            count_squares(
                r#"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"#
            )
        )
    }

    #[test]
    fn p1_example_08() {
        assert_eq!(
            Ok(2),
            count_squares(
                r#".##..
.##.#
.....
#.##.
..##."#
            )
        )
    }

    #[test]
    fn p1_example_09() {
        assert_eq!(
            Ok(5),
            count_squares(
                r#"#.#.#
.....
#.#.#
.....
#.#.#"#
            )
        )
    }

    #[test]
    fn p1_example_10() {
        assert_eq!(
            Ok(30),
            count_squares(
                r#"#####
#####
#####
#####
#####"#
            )
        )
    }

    #[test]
    fn p2_example_01() {
        assert_eq!(
            Ok(1),
            count_squares_with_rotation(
                r#"#...#
.....
.....
.....
#...#"#
            )
        )
    }

    #[test]
    fn p2_example_02() {
        assert_eq!(
            Ok(1),
            count_squares_with_rotation(
                r#".#...
....#
.....
#....
...#."#
            )
        )
    }

    #[test]
    fn p2_example_03() {
        assert_eq!(
            Ok(1),
            count_squares_with_rotation(
                r#"..#..
.....
#...#
.....
..#.."#
            )
        )
    }

    #[test]
    fn p2_example_04() {
        assert_eq!(
            Ok(1),
            count_squares_with_rotation(
                r#"....#..
.......
#......
.......
......#
.......
..#...."#
            )
        )
    }

    #[test]
    fn p2_example_05() {
        assert_eq!(
            Ok(6),
            count_squares_with_rotation(
                r#"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"#
            )
        )
    }

    #[test]
    fn p2_example_06() {
        assert_eq!(
            Ok(6),
            count_squares_with_rotation(
                r#"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."#
            )
        )
    }

    #[test]
    fn p2_example_07() {
        assert_eq!(
            Ok(5),
            count_squares_with_rotation(
                r#"#.###
.##.#
##.##
.#.#.
.##.#"#
            )
        )
    }

    #[test]
    fn p2_example_08() {
        assert_eq!(
            Ok(196),
            count_squares_with_rotation(
                r#"#######
#######
#######
#######
#######
#######
#######"#
            )
        )
    }
}
