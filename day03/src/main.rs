use std::{cmp, fs};

#[derive(PartialEq, Eq)]
enum Field {
    Ground,
    Tree,
}

struct Area {
    area: Vec<Vec<Field>>,
}

impl Area {
    pub fn new(input: &str) -> Self {
        let mut area = Vec::new();
        for line in input.lines() {
            area.push(Vec::new());
            for c in line.trim().chars() {
                if c == '.' {
                    area.last_mut().unwrap().push(Field::Ground);
                } else {
                    area.last_mut().unwrap().push(Field::Tree);
                }
            }
        }
        Area { area }
    }

    pub fn get(&self, x: usize, y: usize) -> Option<&Field> {
        match self.area.get(y) {
            Some(y) => match y.get(x) {
                Some(x) => Some(x),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn has_square_of_size(&self, x: usize, y: usize, size: usize) -> bool {
        *self.get(x, y).unwrap_or(&Field::Ground) == Field::Tree
            && *self.get(x + size, y).unwrap_or(&Field::Ground) == Field::Tree
            && *self.get(x, y + size).unwrap_or(&Field::Ground) == Field::Tree
            && *self.get(x + size, y + size).unwrap_or(&Field::Ground) == Field::Tree
    }

    pub fn max_size_to_check(&self, x: usize, y: usize) -> usize {
        match self.get(x, y) {
            Some(_) => cmp::max(
                0,
                cmp::min(self.area.len() - y, self.area.get(y).unwrap().len() - x),
            ),
            _ => 0,
        }
    }

    pub fn count_squares_at_position(&self, x: usize, y: usize) -> usize {
        let max_size = self.max_size_to_check(x, y);
        let mut result: usize = 0;
        for i in 1..max_size {
            result += if self.has_square_of_size(x, y, i) {
                1
            } else {
                0
            };
        }
        result
    }

    pub fn count_squares(&self) -> usize {
        let mut result: usize = 0;
        for y in 0..self.area.len() {
            for x in 0..self.area.get(y).unwrap().len() {
                result += self.count_squares_at_position(x, y);
            }
        }
        result
    }
}

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();
    let area = Area::new(&input);
    println!("{}", area.count_squares());
}
