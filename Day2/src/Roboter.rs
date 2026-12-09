use std::cmp::{Ordering, PartialOrd};
use std::ffi::c_uint;
use std::ops::{AddAssign, Rem, Sub};
use crate::Roboter::Color::{Size, Violet};

const COLOR_C: u64 = 6;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Default, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub(crate) enum Color {
    #[default]
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Size
}

impl From<u8> for Color {
    fn from(c: u8) -> Self {
        match c {
            0 => Self::Red,
            1 => Self::Orange,
            2 => Self::Yellow,
            3 => Self::Green,
            4 => Self::Blue,
            5 => Self::Violet,
            _ => Self::default(),
        }
    }
}
impl From<char> for Color {
    fn from(c: char) -> Self {
        match c {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => Self::default(),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Default, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub(crate) enum ugly_Color {
    #[default]
    Red,
    Violet,
    Blue,
    Green,
    Yellow,
    Orange,
    Size
}

impl From<u8> for ugly_Color {
    fn from(c: u8) -> Self {
        match c {
            0 => Self::Red,
            1 => Self::Orange,
            2 => Self::Yellow,
            3 => Self::Green,
            4 => Self::Blue,
            5 => Self::Violet,
            _ => Self::default(),
        }
    }
}
impl From<char> for ugly_Color {
    fn from(c: char) -> Self {
        match c {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => Self::default(),
        }
    }
}



#[derive(Debug, Copy, Clone, Default)]
pub(crate) struct Robot {
    pub distance: u64,
    color_pos: Color
}

impl Sub for Color {
    type Output = u8;

    fn sub(self, rhs: Self) -> Self::Output {
        self as u8 - rhs as u8
    }
}

impl Robot {
    pub fn new(distance: u64) -> Robot {
        let mut b = Robot::default();
        b.distance = distance;
        b.color_pos = Color::from((distance %  Size as u64) as u8);
        b
    }

    pub fn follow_inst(&mut self, next: Color){
        //println!("On Color: {:?}; moving to {:?}", self.color_pos, next);
        let mut travel: u64 = 1;
        self.color_pos = Color::from((self.color_pos as u8 + 1) % Size as u8);
        if (next < self.color_pos) {
            travel += (Size - self.color_pos) as u64;
            travel += next as u64;
        }
        else {
            travel += (next - self.color_pos) as u64;
        }

        self.distance += travel;
        self.color_pos = Color::from((self.distance % Size as u64) as u8);
        //7println!("Distance traveled: {}", travel);
    }
}