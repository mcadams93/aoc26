use std::{collections::HashSet, fs};

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn new(c: char) -> Option<Self> {
        match c {
            'r' => Some(Color::Red),
            'o' => Some(Color::Orange),
            'y' => Some(Color::Yellow),
            'g' => Some(Color::Green),
            'b' => Some(Color::Blue),
            'v' => Some(Color::Violet),
            _ => None,
        }
    }
}

struct Barcode {
    input_code: Vec<Option<Color>>,
    num_colors: usize,
}

impl Barcode {
    fn new(s: &str) -> Self {
        let mut input_code = Vec::new();
        let mut available_colors = HashSet::new();

        for c in s.chars() {
            let color = Color::new(c);
            if let Some(c) = color {
                available_colors.insert(c);
            }
            input_code.push(color);
        }

        Barcode {
            input_code,
            num_colors: available_colors.len(),
        }
    }

    fn check_offset(&self, barcode_length: usize, pattern_length: usize, offset: usize) -> bool {
        let mut expected: Option<Color> = None;

        for i in (offset..barcode_length).step_by(pattern_length) {
            if let Some(color) = self.input_code[i] {
                match expected {
                    None => expected = Some(color),
                    Some(exp) if exp != color => {
                        return false;
                    }
                    _ => {}
                }
            }
        }
        true
    }

    fn check_pattern_length(&self, barcode_length: usize, pattern_length: usize) -> bool {
        let mut valid = true;

        for offset in 0..pattern_length {
            valid = self.check_offset(barcode_length, pattern_length, offset);
            if !valid {
                return false;
            }
        }

        valid
    }

    fn cost(&self) -> usize {
        let barcode_length = self.input_code.len();
        let min_pattern_length = self.num_colors.max(1);

        for pattern_length in min_pattern_length..=barcode_length {
            if self.check_pattern_length(barcode_length, pattern_length) {
                return pattern_length;
            }
        }

        barcode_length
    }
}

fn main() {
    let mut input = fs::read_to_string("input.txt").unwrap();
    let mut result = 0;
    for line in input.lines() {
        let barcode = Barcode::new(line.trim());
        result += barcode.cost();
    }
    println!("{}", result);

    input.retain(|c| !c.is_whitespace());
    let barcode = Barcode::new(&input);
    println!("{}", barcode.cost());
}
