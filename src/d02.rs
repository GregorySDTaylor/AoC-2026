use crate::inputs::read_input_file;

pub fn p1() -> Result<String, String> {
    let input = read_input_file("d02p1_input.txt")?;
    let program = input.trim();
    distance_travelled(program).map(|distance| distance.to_string())
}

pub fn p2() -> Result<String, String> {
    let input = read_input_file("d02p1_input.txt")?;
    let program = input.trim();
    max_distance_with_rearrange(program).map(|distance| distance.to_string())
}

enum Waypoint {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl TryFrom<char> for Waypoint {
    type Error = String;

    fn try_from(waypoint: char) -> Result<Waypoint, Self::Error> {
        match waypoint {
            'r' => Ok(Waypoint::R),
            'o' => Ok(Waypoint::O),
            'y' => Ok(Waypoint::Y),
            'g' => Ok(Waypoint::G),
            'b' => Ok(Waypoint::B),
            'v' => Ok(Waypoint::V),
            _ => Err(format!("waypoint {waypoint} not found")),
        }
    }
}

impl Waypoint {
    fn index(&self) -> usize {
        match self {
            Waypoint::R => 0,
            Waypoint::O => 1,
            Waypoint::Y => 2,
            Waypoint::G => 3,
            Waypoint::B => 4,
            Waypoint::V => 5,
        }
    }

    fn distance_from(&self, origin: &Waypoint) -> usize {
        (self.index() + 6 - origin.index() - 1) % 6 + 1
    }
}

#[derive(Default)]
struct WaypointCounts {
    r: usize,
    o: usize,
    y: usize,
    g: usize,
    b: usize,
    v: usize,
}

impl WaypointCounts {
    fn increment(mut self, waypoint: Waypoint) -> Result<Self, String> {
        match waypoint {
            Waypoint::R => {
                self.r = self
                    .r
                    .checked_add(1)
                    .ok_or_else(|| "r count overflowed".to_string())?
            }
            Waypoint::O => {
                self.o = self
                    .o
                    .checked_add(1)
                    .ok_or_else(|| "o count overflowed".to_string())?
            }
            Waypoint::Y => {
                self.y = self
                    .y
                    .checked_add(1)
                    .ok_or_else(|| "y count overflowed".to_string())?
            }
            Waypoint::G => {
                self.g = self
                    .g
                    .checked_add(1)
                    .ok_or_else(|| "g count overflowed".to_string())?
            }
            Waypoint::B => {
                self.b = self
                    .b
                    .checked_add(1)
                    .ok_or_else(|| "b count overflowed".to_string())?
            }
            Waypoint::V => {
                self.v = self
                    .v
                    .checked_add(1)
                    .ok_or_else(|| "v count overflowed".to_string())?
            }
        };
        Ok(self)
    }

    fn get_count(&self, waypoint: &Waypoint) -> usize {
        match waypoint {
            Waypoint::R => self.r,
            Waypoint::O => self.o,
            Waypoint::Y => self.y,
            Waypoint::G => self.g,
            Waypoint::B => self.b,
            Waypoint::V => self.v,
        }
    }
}

struct PrevWaypointAndDistance {
    prev_waypoint: Waypoint,
    distance: usize,
}

fn distance_travelled(program: &str) -> Result<usize, String> {
    program
        .chars()
        .try_fold(
            PrevWaypointAndDistance {
                prev_waypoint: Waypoint::R,
                distance: 0,
            },
            |mut accumulator, char_waypoint| {
                let next_waypoint = Waypoint::try_from(char_waypoint)?;
                let next_distance = next_waypoint.distance_from(&accumulator.prev_waypoint);
                accumulator.prev_waypoint = next_waypoint;
                accumulator.distance = accumulator
                    .distance
                    .checked_add(next_distance)
                    .ok_or_else(|| "distance overflowed".to_string())?;
                Ok(accumulator)
            },
        )
        .map(|accumulator| accumulator.distance)
}

fn max_distance_with_rearrange(program: &str) -> Result<usize, String> {
    // Once you are on one color, it is always optimal to repeat that color,
    // because taking a detour through a preceding color loses a wraparound.
    // This means waypoints can be handled as counted blocks instead of individually.
    // Once you have color counts, you know that they must start with all the rs,
    // then in descending index order, because otherwise you would skip a wraparound

    let waypoint_counts = program.chars().try_fold(
        WaypointCounts::default(),
        |waypoint_counts, char_waypoint| {
            let next_waypoint = Waypoint::try_from(char_waypoint)?;
            waypoint_counts.increment(next_waypoint)
        },
    )?;

    let mut last_waypoint = Waypoint::R;
    let mut max_distance = waypoint_counts
        .r
        .checked_mul(6)
        .ok_or_else(max_distance_overflowed)?;
    for next_waypoint in [
        Waypoint::V,
        Waypoint::B,
        Waypoint::G,
        Waypoint::Y,
        Waypoint::O,
    ] {
        let waypoint_count = waypoint_counts.get_count(&next_waypoint);
        if waypoint_count > 0 {
            max_distance = max_distance
                .checked_add(next_waypoint.distance_from(&last_waypoint))
                .ok_or_else(max_distance_overflowed)?
                .checked_add(
                    (waypoint_count - 1)
                        .checked_mul(6)
                        .ok_or_else(max_distance_overflowed)?,
                )
                .ok_or_else(max_distance_overflowed)?;
            last_waypoint = next_waypoint;
        };
    }
    Ok(max_distance)
}

fn max_distance_overflowed() -> String {
    "max distance overflowed".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_example() {
        let result = distance_travelled("obbvb");
        assert_eq!(result, Ok(16));
    }

    #[test]
    fn self_distance() {
        let result = Waypoint::R.distance_from(&Waypoint::R);
        assert_eq!(6, result);
    }

    #[test]
    fn d2_example_1() {
        assert_eq!(Ok(33), max_distance_with_rearrange("vrvbvg"));
    }

    #[test]
    fn d2_example_2() {
        assert_eq!(Ok(55), max_distance_with_rearrange("groovyyoyo"));
    }

    #[test]
    fn d2_example_3() {
        assert_eq!(Ok(103), max_distance_with_rearrange("roygbvroygbvroygbv"));
    }
}
