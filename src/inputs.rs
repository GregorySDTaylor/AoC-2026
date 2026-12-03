use std::{fs::read_to_string, path::PathBuf};

pub fn read_input_file(input_filename: &str) -> Result<String, String> {
    let mut input_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    input_path.push("inputs");
    input_path.push(input_filename);
    read_to_string(&input_path).map_err(|error| {
        let input_path_string = input_path
            .into_string()
            .unwrap_or("{non-unicode path}".to_string());
        format!("Failed to read {input_path_string}. {error}")
    })
}
