mod d01;
mod d02;
mod d03;
mod d04;
mod d05;
mod d06;
mod inputs;

use std::{env, process::exit};

fn main() {
    if let Some(day_part_arg) = env::args().nth(1) {
        let result = match day_part_arg.as_str() {
            "d01p1" => d01::p1(),
            "d01p2" => d01::p2(),
            "d02p1" => d02::p1(),
            "d02p2" => d02::p2(),
            "d03p1" => d03::p1(),
            "d03p2" => d03::p2(),
            "d04p1" => d04::p1(),
            "d04p2" => d04::p2(),
            "d05p1" => d05::p1(),
            "d05p2" => d05::p2(),
            "d06p1" => d06::p1(),
            _ => {
                eprintln!("specified day/part {} not found", day_part_arg);
                exit(1);
            }
        };
        match result {
            Ok(success) => println!("{success}"),
            Err(error) => {
                eprintln!("{error}");
                exit(1);
            }
        }
    } else {
        println!("specify a day/part to run");
        exit(1);
    }
}
