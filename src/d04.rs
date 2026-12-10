use crate::inputs::read_input_file;

pub fn p1() -> Result<String, String> {
    let input = read_input_file("d04p1_input.txt")?;
    let input_barcodes = input.trim();
    fewest_instructions_list(input_barcodes).map(|fewest| fewest.to_string())
}

pub fn p2() -> Result<String, String> {
    let input = read_input_file("d04p1_input.txt")?;
    let input_barcodes = input.trim();
    fewest_instructions_combined(input_barcodes).map(|fewest| fewest.to_string())
}

#[derive(Clone, PartialEq, Eq, Debug, Copy)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

#[derive(Clone, Debug, Copy)]
enum Damaged {
    Illegible,
    Legible(Color),
}

impl TryFrom<char> for Damaged {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Damaged::Legible(Color::R)),
            'o' => Ok(Damaged::Legible(Color::O)),
            'y' => Ok(Damaged::Legible(Color::Y)),
            'g' => Ok(Damaged::Legible(Color::G)),
            'b' => Ok(Damaged::Legible(Color::B)),
            'v' => Ok(Damaged::Legible(Color::V)),
            '?' => Ok(Damaged::Illegible),
            _ => Err(format!("failed to deserialized Damaged Color: {value}")),
        }
    }
}

fn fewest_instructions_list(input_barcodes: &str) -> Result<usize, String> {
    input_barcodes
        .lines()
        .map(|input_barcode| {
            input_barcode
                .chars()
                .map(Damaged::try_from)
                .collect::<Result<Vec<Damaged>, String>>()
                .and_then(|barcode| fewest_instructions(&barcode))
        })
        .try_fold(0, |accumulator: usize, fewest_result| {
            fewest_result.and_then(|fewest| {
                accumulator
                    .checked_add(fewest)
                    .ok_or("fewest sum overflowed".to_string())
            })
        })
}

fn fewest_instructions(target_barcode: &[Damaged]) -> Result<usize, String> {
    let target_len = target_barcode.len();
    if target_len == 0 {
        return Err("barcode did not have enough characters".to_string());
    }
    'evaluate_candidate: for candidate_len in 1..target_len {
        for start in 0..candidate_len {
            let mut candidate_damaged = Damaged::Illegible;
            for i in (start..target_len).step_by(candidate_len) {
                match target_barcode[i] {
                    Damaged::Illegible => continue,
                    legible_target @ Damaged::Legible(target_color) => match candidate_damaged {
                        Damaged::Illegible => candidate_damaged = legible_target,
                        Damaged::Legible(color) => {
                            if target_color.eq(&color) {
                                continue;
                            } else {
                                continue 'evaluate_candidate;
                            }
                        }
                    },
                };
            }
        }
        return Ok(candidate_len);
    }
    Ok(target_len) // full-length instructions are guaranteed
}

fn fewest_instructions_combined(input_barcode_with_newlines: &str) -> Result<usize, String> {
    input_barcode_with_newlines
        .replace(['\r', '\n'], "")
        .chars()
        .map(Damaged::try_from)
        .collect::<Result<Vec<Damaged>, String>>()
        .and_then(|barcode| fewest_instructions(&barcode))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_example_01() {
        assert_eq!(Ok(3), fewest_instructions_list("rgbrgbrgbr"))
    }

    #[test]
    fn p1_example_02() {
        assert_eq!(Ok(2), fewest_instructions_list("?rv"))
    }

    #[test]
    fn p1_example_03() {
        assert_eq!(Ok(5), fewest_instructions_list("o??v???y"))
    }

    #[test]
    fn p1_example_04() {
        assert_eq!(Ok(4), fewest_instructions_list("??bg?v??"))
    }

    #[test]
    fn p1_example_05() {
        assert_eq!(Ok(1), fewest_instructions_list("??b?????"))
    }

    #[test]
    fn p1_example_06() {
        assert_eq!(Ok(1), fewest_instructions_list("???"))
    }

    #[test]
    fn p1_example_07() {
        assert_eq!(
            Ok(16),
            fewest_instructions_list(
                r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"#
            )
        )
    }

    #[test]
    fn p2_example_01() {
        assert_eq!(
            Ok(16),
            fewest_instructions_combined(
                r#"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"#
            )
        )
    }
}
