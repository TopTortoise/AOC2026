use std::collections::HashMap;
use std::fs;

fn main() {
    let file_name: String = "input.txt".into();

    let content = fs::read_to_string(file_name).expect("could not rea file");

    let mut all_ids: HashMap<isize, isize> = HashMap::new();

    for line in content.lines() {
        let id: isize = line.parse::<isize>().expect("error");

        match all_ids.get_mut(&id) {
            Some(val) => {
                *val = *val + 1;
            }
            None => {
                all_ids.insert(id, 1);
            }
        };
    }
    // println!("{all_ids:#?}");

    let mut ids: [isize; 6] = [
        isize::max_value(),
        isize::max_value(),
        isize::max_value(),
        isize::max_value(),
        isize::max_value(),
        isize::max_value(),
    ];
    let mut smallest = 1;
    let mut count = 0;
    for (key, value) in all_ids {
        if value < ids[smallest] {
            ids[smallest - 1] = key;
            ids[smallest] = value;
        }
        if ids[1] < ids[3] {
            if ids[3] < ids[5] {
                smallest = 5
            } else {
                smallest = 3
            }
        } else {
            if ids[1] < ids[5] {
                smallest = 5;
            } else {
                smallest = 1;
            }
        }
    }

    println!("{ids:#?}");

    println!("answer: {}", ids[0] * ids[2] * ids[4]);
}

/* //[
    684,
    6,
    815,
    6,
    213,
    7,
] */
