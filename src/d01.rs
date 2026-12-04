use crate::inputs::read_input_file;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

pub fn p1() -> Result<String, String> {
    let items = read_items()?;
    unambiguous_max_3_product(items).map(|product| product.to_string())
}

pub fn p2() -> Result<String, String> {
    let items = read_items()?;
    unambiguous_min_3_product(items).map(|product| product.to_string())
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

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct CountSortedItem {
    // member order is intentional to sort by count
    count: usize,
    id: usize,
}

fn unambiguous_max_3_product(list: Vec<usize>) -> Result<usize, String> {
    let max_4_items = list
        .iter()
        .fold(HashMap::new(), |mut count_map, item| {
            *count_map.entry(*item).or_insert(0) += 1;
            count_map
        })
        .into_iter()
        .map(|item| CountSortedItem {
            id: item.0,
            count: item.1,
        })
        .fold(
            BinaryHeap::with_capacity(5),
            |mut max_4_heap, count_sorted_item| {
                max_4_heap.push(Reverse(count_sorted_item));
                if max_4_heap.len() > 4 {
                    max_4_heap.pop();
                };
                max_4_heap
            },
        )
        .into_sorted_vec();
    if max_4_items.len() < 3 {
        return Err("fewer than 3 items".to_string());
    } else if max_4_items.len() == 4
        && max_4_items.get(2).map(|item| item.0.count)
            == max_4_items.get(3).map(|item| item.0.count)
    {
        return Err("the top 3 are ambiguous".to_string());
    }
    max_4_items
        .iter()
        .take(3)
        .try_fold(1, |product: usize, item| {
            product
                .checked_mul(item.0.id)
                .ok_or_else(|| "product overflowed".to_string())
        })
}

fn unambiguous_min_3_product(list: Vec<usize>) -> Result<usize, String> {
    let min_4_items = list
        .iter()
        .fold(HashMap::new(), |mut count_map, item| {
            *count_map.entry(*item).or_insert(0) += 1;
            count_map
        })
        .into_iter()
        .map(|item| CountSortedItem {
            id: item.0,
            count: item.1,
        })
        .fold(
            BinaryHeap::with_capacity(5),
            |mut max_4_heap, count_sorted_item| {
                max_4_heap.push(count_sorted_item);
                if max_4_heap.len() > 4 {
                    max_4_heap.pop();
                };
                max_4_heap
            },
        )
        .into_sorted_vec();
    if min_4_items.len() < 3 {
        return Err("fewer than 3 items".to_string());
    } else if min_4_items.len() == 4
        && min_4_items.get(2).map(|item| item.count) == min_4_items.get(3).map(|item| item.count)
    {
        return Err("the top 3 are ambiguous".to_string());
    }
    min_4_items
        .iter()
        .take(3)
        .try_fold(1, |product: usize, item| {
            product
                .checked_mul(item.id)
                .ok_or_else(|| "product overflowed".to_string())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_ITEMS: [usize; 21] = [
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];

    #[test]
    fn p1_example() {
        let result = unambiguous_max_3_product(EXAMPLE_ITEMS.to_vec());
        assert_eq!(result, Ok(186276));
    }

    #[test]
    fn p2_example() {
        let result = unambiguous_min_3_product(EXAMPLE_ITEMS.to_vec());
        assert_eq!(result, Ok(193050));
    }

    const ONLY_1_ID: [usize; 3] = [57, 57, 57];

    #[test]
    fn only_1_throws() {
        let result = unambiguous_max_3_product(ONLY_1_ID.to_vec());
        assert_eq!(result, Err("fewer than 3 items".to_string()));
    }

    const AMBIGUOUS: [usize; 4] = [57, 58, 59, 60];

    #[test]
    fn ambiguous_throws() {
        let result = unambiguous_max_3_product(AMBIGUOUS.to_vec());
        assert_eq!(result, Err("the top 3 are ambiguous".to_string()));
    }
}
