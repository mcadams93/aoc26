use std::fs;

struct WayPoints {
    wp: Vec<char>,
    pos: usize,
}

impl WayPoints {
    fn find_next(wp: &Vec<char>, pos: &mut usize, needle: char) -> usize {
        let mut i = *pos;
        let mut steps = 0;
        loop {
            i = (i + 1) % wp.len();
            steps += 1;
            if wp[i] == needle {
                *pos = i;
                return steps;
            }
        }
    }

    fn new(input: String, start: char) -> WayPoints {
        let mut count = input.chars().count();
        WayPoints {
            wp: input.chars().collect(),
            pos: WayPoints::find_next(&input.chars().collect(), &mut count, start),
        }
    }

    fn walk(&mut self, input: String) -> usize {
        let mut result: usize = 0;
        for c in input.chars() {
            result += Self::find_next(&self.wp, &mut self.pos, c);
        }

        result
    }
}

fn main() {
    let input = fs::read_to_string("input.txt").unwrap().trim().to_string();
    let wps = "roygbv".to_string();
    let mut way_points = WayPoints::new(wps, 'r');
    let result = way_points.walk(input);
    println!("{}", result);
}
