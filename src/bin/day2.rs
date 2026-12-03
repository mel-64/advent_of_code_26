use anyhow::Result;
use std::{collections::HashMap, io::BufRead};

static MAP: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() -> Result<()> {
    let buf = lib::get_input(2)?;
    let mut iter = buf.lines();
    while let Some(Ok(line)) = iter.next() {
        let distance = calc_distance(&line);
        let longest = transform_to_longest(&line);
        let longest_distance = calc_distance(&longest);
        println!("Normal distance: {distance}");
        println!("Longest distance: {longest_distance}");
    }
    Ok(())
}

fn calc_distance(path: &str) -> usize {
    fn next(distance: &mut usize, current_pos: &mut usize) {
        *distance += 1;
        *current_pos += 1;
        *current_pos %= 6;
    }

    let mut distance = 0;
    let mut current_pos = 0;

    for instruction in path.chars() {
        let instruction = char_to_usize(instruction);
        next(&mut distance, &mut current_pos);

        while current_pos % 6 != instruction {
            next(&mut distance, &mut current_pos);
        }
    }
    distance
}

fn transform_to_longest(path: &str) -> String {
    let mut hs: HashMap<char, usize> = HashMap::new();

    path.chars().for_each(|c| {
        let count = hs.entry(c).or_default();
        *count += 1;
    });

    let mut res = String::new();
    let mut new_map = MAP[1..MAP.len()].to_vec();

    new_map.push(MAP[0]);
    new_map.reverse();

    for c in new_map.iter() {
        let count = hs.entry(*c).or_default();
        (0..*count).for_each(|_v| res.push(*c));
    }
    res
}

fn char_to_usize(c: char) -> usize {
    MAP.iter().enumerate().find(|(_i, v)| *v == &c).unwrap().0
}
