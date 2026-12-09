pub mod Roboter;

use std::cmp::Ordering;
use std::collections::HashMap;
use std::fs;
use crate::Roboter::{ugly_Color, Color, Robot};


fn main() {
    let input_str = fs::read_to_string("input.txt").unwrap();
    let mut r = Roboter::Robot::default();
    for i in input_str.chars() {
        r.follow_inst(Color::try_from(i).unwrap());
    }
    println!("{:?}", r);

    // optimized
    let mut inst_char: Vec<char> = input_str.clone().chars().collect();
    inst_char.sort_by(|a, b| ugly_Color::from(*a).cmp(&ugly_Color::from(*b)));
    println!("{:?}", inst_char);
    r = Roboter::Robot::default();
    for i in inst_char {
        r.follow_inst(Color::try_from(i).unwrap());
    }
    println!("{:?}", r);
}
