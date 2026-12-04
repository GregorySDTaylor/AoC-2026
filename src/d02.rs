use crate::inputs::read_input_file;

pub fn p1() -> Result<String, String> {
    let input = read_input_file("d02p1_input.txt")?;
    let program = input.trim();
    distance_travelled(program).map(|distance| distance.to_string())
}

fn waypoint_index(waypoint: char) -> Result<usize, String> {
    match waypoint {
        'r' => Ok(0),
        'o' => Ok(1),
        'y' => Ok(2),
        'g' => Ok(3),
        'b' => Ok(4),
        'v' => Ok(5),
        _ => Err("waypoint not found".to_string()),
    }
}

fn distance_travelled(program: &str) -> Result<usize, String> {
    let mut current_waypoint;
    let mut next_waypoint;
    let mut count: usize = 0;
    for target in program.chars() {
        current_waypoint = count % 6;
        next_waypoint = waypoint_index(target)?;
        count += next_waypoint;
        if next_waypoint <= current_waypoint {
            count += 6;
        }
        count -= current_waypoint;
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_example() {
        let result = distance_travelled("obbvb");
        assert_eq!(result, Ok(16));
    }
}
