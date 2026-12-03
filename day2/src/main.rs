use std::collections::HashMap;
use std::fs;
use std::io::Write;

fn fill_matrix(matrix: &mut HashMap<String, u16>) {
    let waypoints: String = "roygbv".into();

    let mut count = 0;
    for c in waypoints.clone().chars() {
        let mut inner_count = 6 - count;
        for v in waypoints.clone().chars() {
            let mut name: String = c.to_string();
            name.push(v);
            let mut dist = inner_count;
            if c == v {
                dist = 6;
            }

            matrix.insert(name, dist);

            inner_count = ((inner_count + 1) % 6)
        }

        count += 1;
    }
}


fn sort_file(contents: &String, matrix: &mut HashMap<String, u16>){
    //                r o y g b v 
    let mut counts = [0,0,0,0,0,0];
    let mut  waypoints: String = "oygbvr".into();

    contents.chars().for_each(|c| {
        match c{
            'r' => counts[0] += 1,
            'o' => counts[1] += 1,
            'y' => counts[2] += 1,
            'g' => counts[3] += 1,
            'b' => counts[4] += 1,
            'v' => counts[5] += 1,
            _ =>{}
        }
    });
    let curr: char = 'r';


    let mut new_file = fs::File::create("sorted_input.txt").unwrap();
    for i in 0..6 {

        let index = (6-i)%6;
        let character =  waypoints.pop().unwrap() as u8;
        println!("{} {index} {i} {}", character as char, counts[index]);
        for j in 0..counts[index]{
            new_file.write(&[character]);
        }

    }







}

fn main() {


    let waypoints: String = "roygbv".into();

    let mut matrix: HashMap<String, u16> = HashMap::new();

    fill_matrix(&mut matrix);
    let programm_file: String = "input.txt".into();
    let content = fs::read_to_string(programm_file).expect("couldn read {prorgram_file}");

    sort_file(&content, &mut matrix);

    let content = fs::read_to_string("sorted_input.txt").expect("couldn read {prorgram_file}"); 

    // println!("{matrix:#?}");
    // return;
    let mut prev: char = ' ';
    let mut curr: char = 'r';
    let mut distance = 0;
    let mut count = 0;
    for c in content.chars() {
        // count+=1;
        // println!("{:X}",c as u32);
        if c == 0xA as char{
            continue;
        }
        prev = curr;
        curr = c;
        let key = format!("{}{}",prev,curr);
        distance += matrix.get(&key).unwrap();
        // println!("key is: {key} {distance}");

    }
    println!("distance: {distance}");
}
