use std::{
    cmp,
    collections::HashSet,
    fmt::{self, Debug},
    fs,
};

#[derive(PartialEq, Eq)]
enum Field {
    Ground,
    Tree,
}

impl Debug for Field {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Field::Ground => write!(f, "."),
            Field::Tree => write!(f, "#"),
        }
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Coordinate {
    x: usize,
    y: usize,
}

impl Coordinate {
    pub fn new(x: usize, y: usize) -> Self {
        Coordinate { x, y }
    }
}

#[derive(PartialEq, Eq, Hash)]
struct Square {
    coordinates: Vec<Coordinate>,
}

impl Square {
    pub fn new(lu: Coordinate, ru: Coordinate, ll: Coordinate, rl: Coordinate) -> Self {
        let mut c = vec![lu, ru, ll, rl];
        c.sort();
        Square { coordinates: c }
    }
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

    pub fn get(&self, x: Option<usize>, y: Option<usize>) -> Option<&Field> {
        if x.is_none() || y.is_none() {
            return None;
        };
        match self.area.get(y.unwrap()) {
            Some(y) => match y.get(x.unwrap()) {
                Some(x) => Some(x),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn has_square_of_size_with_rotation(
        &self,
        x: usize,
        y: usize,
        size: usize,
        rotation: usize,
    ) -> Option<Square> {
        let left_upper_x = Some(x);
        let left_upper_y = Some(y);
        let left_upper = self
            .get(left_upper_x, left_upper_y)
            .unwrap_or(&Field::Ground);

        let right_upper_x = (x + size).checked_sub(rotation);
        let right_upper_y = Some(y + rotation);
        let right_upper = self
            .get(right_upper_x, right_upper_y)
            .unwrap_or(&Field::Ground);

        let left_lower_x = x.checked_sub(rotation);
        let left_lower_y = (y + size).checked_sub(rotation);
        let left_lower = self
            .get(left_lower_x, left_lower_y)
            .unwrap_or(&Field::Ground);

        let right_lower_x = (x + size).checked_sub(2 * rotation);
        let right_lower_y = Some(y + size);
        let right_lower = self
            .get(right_lower_x, right_lower_y)
            .unwrap_or(&Field::Ground);

        let res = *left_upper == Field::Tree
            && *right_upper == Field::Tree
            && *left_lower == Field::Tree
            && *right_lower == Field::Tree;

        if res {
            Some(Square::new(
                Coordinate::new(left_upper_x.unwrap(), left_upper_y.unwrap()),
                Coordinate::new(right_upper_x.unwrap(), right_upper_y.unwrap()),
                Coordinate::new(left_lower_x.unwrap(), left_lower_y.unwrap()),
                Coordinate::new(right_lower_x.unwrap(), right_lower_y.unwrap()),
            ))
        } else {
            None
        }
    }

    pub fn max_size_to_check(&self, x: usize, y: usize) -> usize {
        match self.get(Some(x), Some(y)) {
            Some(_) => cmp::max(
                0,
                cmp::min(self.area.len() - y, self.area.get(y).unwrap().len() - x),
            ),
            _ => 0,
        }
    }

    pub fn count_squares_at_position_with_rotation(
        &self,
        x: usize,
        y: usize,
        rotation: bool,
        squares: &mut HashSet<Square>,
    ) {
        let max_size = if rotation {
            self.area.len()
        } else {
            self.max_size_to_check(x, y)
        };
        for i in 1..max_size {
            let max_rotation = if rotation { max_size } else { 1 };
            for r in 0..max_rotation {
                let square = self.has_square_of_size_with_rotation(x, y, i, r);
                if square.is_some() {
                    let unwrapped = Option::unwrap(square);
                    squares.insert(unwrapped);
                }
            }
        }
    }

    pub fn count_squares(&self, rotation: bool) -> usize {
        let mut squares = HashSet::new();
        for y in 0..self.area.len() {
            for x in 0..self.area.get(y).unwrap().len() {
                self.count_squares_at_position_with_rotation(x, y, rotation, &mut squares);
            }
        }
        squares.len()
    }
}

#[cfg(test)]
mod tests;

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();
    let area = Area::new(&input);
    println!("{}", area.count_squares(false));
    println!("{}", area.count_squares(true));
}
