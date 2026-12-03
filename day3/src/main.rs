use std::{fs, isize};

fn main() {
    let map: String = "input.txt".into();

    let map_content = fs::read_to_string(map).expect("could not read input text");

    let mut map: Vec<Vec<u8>> = Vec::new();

    for line in map_content.lines() {
        map.push(line.as_bytes().to_vec());
    }

    let mut box_counter = 0;

    let mut curr_y = 0;
    let max_columns = map.len();
    // println!("{max_columns}");
    for line in &map {
        let line_length = line.len();
        for i in 0..(line_length - 1) {
            if line[i] == '#' as u8 {
                let mut distances: Vec<(usize, usize)> = Vec::new();
                let mut dist_x = 0;
                let max_x = line_length - curr_y;//this is wrong
                let max_y = max_columns - i;//this is wrong use linelength and max columns instead
                for x_check in (i + 1)..(max_x+i) {
                    dist_x += 1;
                    let mut dist_y = 0;
                    for y_check in curr_y..(max_y+curr_y) {
                        if map[y_check][x_check] == '#' as u8 {
                            distances.push((dist_x, dist_y));
                            // println!()
                        }
                        dist_y += 1;
                    }

                    // println!("y: {} x: {} z+dist: {}", y+dist_x, i, i+dist_x);
                }

                for (x, y) in distances {
                    // println!("curr: {i} {curr_y}\ndist: {x},{y}");
                    if ((i as isize - y as isize)) < 0 || x + curr_y >= max_columns || curr_y + y + x >= max_columns || (i-y)+x >= line_length {
                        continue;
                    }
                    // println!("curr: {i} {curr_y}\ndist: {x},{y}\n");
                    if map[curr_y + x][i - y] == '#' as u8
                        && map[curr_y + x + y][(i - y) + x] == '#' as u8
                    {
                        // println!("distance\n{dist_x} {}{i} {}{j}\n{} {}",line[i],line[], )
                        box_counter += 1;
                    }
                }
            }
        }
        curr_y += 1;
    }

    println!("boxes: {box_counter}");
}
