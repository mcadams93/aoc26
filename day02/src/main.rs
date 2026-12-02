use std::{collections::HashMap, fs};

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
        WayPoints {
            wp: input.chars().collect(),
            pos: input.chars().position(|c| c == start).expect("error"),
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

fn rearrange_program(mut way_points: String, input: String, start: char) -> String {
    let mut result = String::new();
    let mut map: HashMap<char, i32> = HashMap::new();
    for c in input.chars() {
        map.entry(c)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    let mut current = start;
    let mut index = way_points.find(start).expect("error");
    loop {
        if map.contains_key(&current) {
            for _ in 0..*map.get(&current).expect("error") {
                result.push(current);
            }
        }
        way_points.remove(index);
        if way_points.is_empty() {
            break;
        }
        index = (index + way_points.len() - 1) % way_points.len();
        current = way_points.chars().nth(index).expect("error");
    }

    result
}

fn main() {
    let input = fs::read_to_string("input.txt").unwrap().trim().to_string();
    let wps = "roygbv".to_string();
    {
        let mut way_points = WayPoints::new(wps.clone(), 'r');
        let result = way_points.walk(input.clone());
        println!("{}", result);
    }

    {
        let mut way_points = WayPoints::new(wps.clone(), 'r');
        let program = rearrange_program(wps, input.clone(), 'r');
        let result = way_points.walk(program);
        println!("{}", result);
    }
}
