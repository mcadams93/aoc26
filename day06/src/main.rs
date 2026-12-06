use std::cmp::PartialEq;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::hash::{Hash, Hasher};

#[derive(Debug)]
struct Light {
    key: i32,
    connected: Vec<i32>,
}

impl Light {
    fn new(key: i32, value: i32) -> Self {
        Light {
            key,
            connected: vec![value],
        }
    }

    fn add_connection(&mut self, other: i32) {
        if self.connected.contains(&other) {
            return;
        }
        self.connected.push(other);
    }

    fn is_corner(&self) -> bool {
        self.connected.len() == 2
    }

    fn is_border(&self) -> bool {
        self.connected.len() == 3
    }
}

impl Hash for Light {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.key.hash(state);
    }
}

impl PartialEq for Light {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for Light {}

fn insert_or_update(set: &mut HashMap<i32, Light>, key: i32, value: i32) {
    let res = set.get_mut(&key);
    match res.is_none() {
        true => {
            set.insert(key, Light::new(key, value));
        }
        false => {
            res.unwrap().add_connection(value);
        }
    }
}

fn parse_line(line: &str, set: &mut HashMap<i32, Light>) {
    let mut split = line.split("-");
    let light_id = split.next().unwrap().parse::<i32>().unwrap();
    let connections = split.next().unwrap().split(",");
    for c in connections {
        let i = c.parse::<i32>().unwrap();
        insert_or_update(set, light_id, i);
        insert_or_update(set, i, light_id);
    }
}

fn find_corners(set: &HashMap<i32, Light>) -> Vec<i32> {
    set.iter()
        .filter(|(_key, value)| value.is_corner())
        .map(|(key, _val)| *key)
        .collect()
}

fn build_grid(set: &HashMap<i32, Light>, corners: &[i32]) -> Vec<Vec<i32>> {
    let mut visited = HashSet::new();
    let mut curr = set.get(corners.first().unwrap()).unwrap();
    let mut result = vec![vec![curr.key]];
    visited.insert(curr.key);

    // build the top border
    loop {
        let mut border = set.get(&curr.key).unwrap().connected.iter().filter(|b| {
            (set.get(b).unwrap().is_border() || set.get(b).unwrap().is_corner())
                && visited.insert(**b)
        });
        let test = border.next().unwrap();
        curr = set.get(test).unwrap();
        result.push(vec![curr.key]);
        if curr.is_corner() {
            break;
        }
    }
    // first corner again
    let mut prev_row_start = set.get(corners.first().unwrap()).unwrap();
    // first value in the second row
    let mut curr_row = 1;
    loop {
        let curr_row_start = set
            .get(
                prev_row_start
                    .connected
                    .iter()
                    .find(|l| !visited.contains(*l))
                    .unwrap(),
            )
            .unwrap();
        visited.insert(curr_row_start.key);
        result.get_mut(0).unwrap().push(curr_row_start.key);

        curr = curr_row_start;

        for i in 1..result.len() {
            curr = set
                .get(
                    curr.connected
                        .iter()
                        .filter(|l| !visited.contains(*l))
                        .find(|&l| {
                            set.get(l)
                                .unwrap()
                                .connected
                                .contains(result.get(i).unwrap().get(curr_row - 1).unwrap())
                        })
                        .unwrap(),
                )
                .unwrap();
            visited.insert(curr.key);
            result.get_mut(i).unwrap().push(curr.key);
        }
        if curr_row_start.is_corner() {
            break;
        }
        prev_row_start = curr_row_start;
        curr_row += 1;
    }
    result
}

fn find_pos(grid: &[Vec<i32>], id: i32) -> (i32, i32) {
    for x in 0..grid.len() {
        for y in 0..grid.get(x).unwrap().len() {
            if *grid.get(x).unwrap().get(y).unwrap() == id {
                return (x as i32, y as i32);
            }
        }
    }

    (0, 0)
}

fn linear_algebra(grid: &[Vec<i32>]) -> (i32, i32) {
    let pos_one = find_pos(grid, 1);
    let pos_two = find_pos(grid, 2);
    let pos_three = find_pos(grid, 3);

    let pos_target = find_pos(grid, 2026);

    let target_one = (47, 30);
    let target_two = (29, 59);
    let target_three = (56, 35);

    // Differences relative to ID 1
    let d2 = (pos_two.0 - pos_one.0, pos_two.1 - pos_one.1);
    let d3 = (pos_three.0 - pos_one.0, pos_three.1 - pos_one.1);

    let dt2 = (target_two.0 - target_one.0, target_two.1 - target_one.1);
    let dt3 = (target_three.0 - target_one.0, target_three.1 - target_one.1);

    let det = d2.0 * d3.1 - d3.0 * d2.1;

    let target_x = (
        (dt2.0 * d3.1 - dt3.0 * d2.1) / det,
        (d2.0 * dt3.0 - d3.0 * dt2.0) / det,
    );
    let target_y = (
        (dt2.1 * d3.1 - dt3.1 * d2.1) / det,
        (d2.0 * dt3.1 - d3.0 * dt2.1) / det,
    );

    let d_target = (pos_target.0 - pos_one.0, pos_target.1 - pos_one.1);

    let final_x = target_one.0 + d_target.0 * target_x.0 + d_target.1 * target_x.1;
    let final_y = target_one.1 + d_target.0 * target_y.0 + d_target.1 * target_y.1;

    (final_x, final_y)
}

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();
    let mut set: HashMap<i32, Light> = HashMap::new();

    for line in input.lines() {
        parse_line(line.trim(), &mut set);
    }
    let corners = find_corners(&set);
    let grid = build_grid(&set, &corners);

    let mid_col = grid.get(grid.len() / 2).unwrap();

    println!("{}", mid_col.get(mid_col.len() / 2).unwrap());

    let target_location = linear_algebra(&grid);
    println!("{}, {}", target_location.0, target_location.1);
}
