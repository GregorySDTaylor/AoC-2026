use crate::inputs::read_input_file;
use std::collections::HashMap;

pub fn p1() -> Result<String, String> {
    let items = read_items()?;
    product_of_3_most_common_items(items).map(|product| product.to_string())
}

pub fn p2() -> Result<String, String> {
    let items = read_items()?;
    product_of_3_least_common_items(items).map(|product| product.to_string())
}

fn read_items() -> Result<Vec<usize>, String> {
    let items: Vec<usize> = read_input_file("d01p1_input.txt")?
        .split_whitespace()
        .map(|string| {
            string
                .parse::<usize>()
                .map_err(|error| format!("Failed to parse {string} into usize. {error}"))
        })
        .collect::<Result<Vec<usize>, String>>()?;
    Ok(items)
}

fn product_of_3_most_common_items(list: Vec<usize>) -> Result<usize, String> {
    let item_counts = items_sorted_by_count(list);
    let most_common_entries = item_counts.iter().rev();
    unambiguous_top_3(most_common_entries)
}

fn product_of_3_least_common_items(list: Vec<usize>) -> Result<usize, String> {
    let item_counts = items_sorted_by_count(list);
    let most_common_entries = item_counts.iter();
    unambiguous_top_3(most_common_entries)
}

fn items_sorted_by_count(list: Vec<usize>) -> Vec<(usize, usize)> {
    let mut item_counts = list
        .iter()
        .fold(
            HashMap::new(),
            |mut accumulator: HashMap<usize, usize>, item| {
                *accumulator.entry(*item).or_insert(0) += 1;
                accumulator
            },
        )
        .into_iter()
        .collect::<Vec<(usize, usize)>>();
    item_counts.sort_by_key(|entry| entry.1);
    item_counts
}

fn unambiguous_top_3<'a>(
    mut most_common_entries: impl Iterator<Item = &'a (usize, usize)>,
) -> Result<usize, String> {
    let mut product: usize = 1;
    for _ in 0..2 {
        product = product
            .checked_mul(
                most_common_entries
                    .next()
                    .map(|entry| entry.0)
                    .ok_or_else(err_fewer_than_3)?,
            )
            .ok_or_else(err_overflow)?;
    }
    let third_entry = most_common_entries.next().ok_or_else(err_fewer_than_3)?;
    product = product
        .checked_mul(third_entry.0)
        .ok_or_else(err_overflow)?;
    if let Some(fourth_entry) = most_common_entries.next()
        && fourth_entry.1 == third_entry.1
    {
        return Err("the top 3 are ambiguous".to_string());
    }
    Ok(product)
}

fn err_fewer_than_3() -> String {
    "fewer than 3 items".to_string()
}

fn err_overflow() -> String {
    "product overflowed".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_ITEMS: [usize; 21] = [
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];

    #[test]
    fn p1_example() {
        let result = product_of_3_most_common_items(EXAMPLE_ITEMS.to_vec());
        assert_eq!(result, Ok(186276));
    }

    #[test]
    fn p2_example() {
        let result = product_of_3_least_common_items(EXAMPLE_ITEMS.to_vec());
        assert_eq!(result, Ok(193050));
    }
}
