use std::{collections::HashMap, fs, println};

const FILE: &str = "input.txt";

fn main() {
    let mut table = HashMap::new();
    let reader = fs::read_to_string(FILE).expect("error: could not read");
    let lines = reader.lines();
    for line in lines {
        if table.get(line).is_none() {
            table.insert(line, 1);
        } else {
            table.insert(line, table.get(line).unwrap() + 1);
        }
    }

    let mut entries: Vec<_> = table.iter().collect();

    entries.sort_by(|a, b| b.1.cmp(a.1));

    entries.reverse();

    let top_three: Vec<_> = entries
        .into_iter()
        .take(3)
        .map(|(key, _)| key.parse::<i32>().unwrap())
        .collect();

    println!("{}", top_three[0]*top_three[1]*top_three[2]);
}