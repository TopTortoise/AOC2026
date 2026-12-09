use std::collections::HashSet;
use std::{fs, usize};

fn main() {
    let input_file = "input.txt";
    let contents = fs::read_to_string(input_file).expect("could not read input file");

    let big_line = contents.replace("\n","");
    println!("{big_line}");

    let (big_pat,size) = get_pattern(&big_line);

    let uniques: HashSet<char> = big_pat.iter().map(|(ch, _)| *ch).collect();


    let min = uniques.len();

    println!("{uniques:#?}\n size: {min}");

    let code_len = get_code_len(big_pat, min, big_line.len());

    println!("answer :{code_len}");

    return;

    let mut num_of_instructions = 0;
    for line in contents.lines() {
        let (patterns, size) = get_pattern(&line.to_string());
        let line_length = line.len();
        if size <= 1 {
            //add 1 to
            num_of_instructions += 1;
        }
        //more than 1 char in line
        else {
            let uniques: HashSet<char> = patterns.iter().map(|(ch, _)| *ch).collect();
            // println!("unieqes: {uniques:#?} {line}");

            let test_code: String = uniques.iter().map(|ch| ch.to_string()).collect();
            let min_len = test_code.len();

            // println!("min len is: {min_len}");
            let code_len = get_code_len(patterns, min_len, line_length);
            println!("{line}\nline_len:{line_length}\ncode: {code_len}\n\n");

            num_of_instructions += code_len;

            // continue;

            // let (mut test_pattern, _) = get_pattern(&test_code);

            let mut _trash = 0;

            // let mut permutations = gen_permutations(&test_code);

            /* let pp = get_pattern(&"rrygrvrr".to_string());
            let pat = get_pattern(&"r?ygrvrr".to_string());

            let mut t = true;
            let tt = is_fit("rrygrvrr".to_string(), "r?ygrvrr".to_string());
            println!("tt: {tt}");
            println!("answer : {t}");
            return; */
        }
    }
    println!("answer {num_of_instructions}");
}

/* fn factorial(n: usize) -> usize {
    if n <= 1 {
        return 1;
    }
    return n * factorial(n - 1);
} */

fn get_code_len(pattern: Vec<(char, usize)>, min_len: usize, max_len: usize) -> usize {
    let mut size = min_len;
    let mut found = true;
    let mut not_unique = false;
    let mut pat_set: HashSet<(char, usize)> = HashSet::new();
    while size < max_len{
        pat_set = HashSet::new();
        // println!("size {size}");
        not_unique = false;
        // println!("pattern is {pattern:#?}");

        'inner: for (ch, index) in &pattern {
            let code_index = index % size;

            for (set_char, set_index) in &pat_set {
                if *set_char != *ch && *set_index == code_index {
                    not_unique = true;
                    break 'inner;
                }
            }
            pat_set.insert((*ch, code_index));
        }
        found = !not_unique;
        if found{
            break;
        }
        // println!("{set:#?}");
        size += 1;
    }
    // println!("pat_set: {} pattern: {}",pat_set.len(),pattern.len());
    // println!("p set is: {pat_set:#?} {size}");
    size
}

fn gen_permutations(code: &String) -> Vec<String> {
    let mut to_return: Vec<String> = Vec::new();
    if code.len() <= 1 {
        return vec![code.to_string()];
    }

    let length = code.len();

    for i in 0..length {
        let index = (i) % length;
        //removes first char
        let mut rest_of_string = code.clone();
        let keep_str = rest_of_string.remove(index);

        // println!("{rest_of_string:#?} {first_char}");
        //get permutations of rest of string
        let part_perm = gen_permutations(&rest_of_string);
        //add permutations of rest of string to first char
        for perm in part_perm {
            let mut permutation: String = keep_str.to_string();
            permutation.push_str(&perm);
            to_return.push(permutation);
        }
    }
    to_return
}

fn is_fit(code: String, patterns: String) -> bool {
    let strings: Vec<String> = patterns
        .chars()
        .collect::<Vec<char>>()
        .chunks(code.len())
        .map(|chunk| chunk.iter().collect::<String>())
        .collect::<Vec<String>>();
    let mut fits = true;
    for s in strings {
        for i in 0..s.len() {
            let firs_pattern = s.get(i..i + 1).unwrap();
            let code_pattern = code.get(i..i + 1).unwrap();
            // println!("{code} : {patterns} -> {firs_pattern} {code_pattern}");
            fits = fits && (firs_pattern.eq("?") || firs_pattern.eq(code_pattern));
        }
    }

    fits
}

fn get_pattern(line: &String) -> (Vec<(char, usize)>, usize) {
    let mut to_return: Vec<(char, usize)> = Vec::new();
    let line = line.clone();
    let binding = line.chars().find(|ch| ch.is_alphabetic());
    let first_ch = binding.iter().nth(0);
    if first_ch.is_none() {
        return (Vec::new(), 0);
    }
    let first_ch = first_ch.unwrap();
    let mut size = 1;

    for (index, ch) in line.chars().enumerate() {
        if ch.is_alphabetic() {
            if *first_ch != ch {
                size += 1;
            }

            to_return.push((ch, index));
        }
    }

    (to_return, size)
}
