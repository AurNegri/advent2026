use std::{collections::HashMap, fs, println};

const FILE: &str = "input.txt";
const TEST: &str = "test.txt";

fn main() {
    let reader = fs::read_to_string(FILE).expect("could not read, error");
    let mut distance = 0;
    let mut curr = 'r';
    let mut table = HashMap::new();

    for c in reader.chars() {
        if table.get(&get_pos(c)).is_none() {
            table.insert(get_pos(c), 1);
        } else {
            table.insert(get_pos(c), table.get(&get_pos(c)).unwrap() + 1);
        }
    }

    // println!("table: {:?}", table);

    for _c in reader.chars() {
        let max = *table.keys().max_by_key(|k| calculate_dist(get_pos(curr), **k)).unwrap();
        let count = table.get_mut(&max).unwrap();
        *count -= 1;

        // println!("max: {}", max);

        if *count == 0 {
            table.remove(&max);
        }
        distance += calculate_dist(get_pos(curr), max);
        curr = get_char(max);
    }

    println!("{}", distance);
}

fn get_pos(c: char) -> i32 {
    match c {
        'r' => return 1,
        'o' => return 2,
        'y' => return 3,
        'g' => return 4,
        'b' => return 5,
        'v' => return 6,
        _ => return -1
    };
}

fn get_char(pos: i32) -> char {
    match pos {
        1 => return 'r',
        2 => return 'o',
        3 => return 'y',
        4 => return 'g',
        5 => return 'b',
        6 => return 'v',
        _ => return '0'
    };
}

fn calculate_dist(curr: i32, dest: i32) -> i32 {
    if dest > curr {
        return dest - curr;
    } else if dest == curr {
        return 6;
    } else {
        return 6 - curr + dest;
    }
}