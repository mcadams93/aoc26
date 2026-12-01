use std::{collections::HashMap, fs};

fn distinct_keys() -> HashMap<i32, i32> {
    let input = fs::read_to_string("input.txt").unwrap();
    let mut map: HashMap<i32, i32> = HashMap::new();
    for line in input.lines() {
        map.entry(line.trim().parse().unwrap())
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    map
}

fn find_top_3(map: HashMap<i32, i32>, cmp: &dyn Fn(i32, i32) -> bool, start: i32) -> i32 {
    let mut found_keys = Vec::new();
    let mut result = 1;
    for _ in 1..=3 {
        let mut curr_key = 0;
        let mut curr_min = start;
        map.iter().for_each(|(key, val)| {
            if cmp(*val, curr_min) && !found_keys.contains(key) {
                curr_key = *key;
                curr_min = *val;
            }
        });
        found_keys.push(curr_key);
        result *= curr_key;
    }
    result
}

fn most_common() {
    let map = distinct_keys();

    fn cmp(l: i32, r: i32) -> bool {
        l > r
    }

    let result = find_top_3(map, &cmp, 0);
    println!("Result is {}", result);
}

fn least_common() {
    let map = distinct_keys();

    fn cmp(l: i32, r: i32) -> bool {
        l < r
    }

    let result = find_top_3(map, &cmp, i32::MAX);
    println!("Result is {}", result);
}

fn main() {
    most_common();
    least_common();
}
