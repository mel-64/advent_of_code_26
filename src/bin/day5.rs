use std::{collections::HashSet, io::BufRead};

use anyhow::Result;

use crate::Key::{App, Bksp, Div, Mul, Null, Oct, Rep};

fn main() -> Result<()> {
    let buf = lib::get_input(5)?;
    let mut keys = buf
        .lines()
        .next()
        .unwrap()?
        .split(' ')
        .map(|v| Key::parse(v).unwrap())
        .collect::<Vec<Key>>();
    let _ = keys.push_mut(Key::Null);

    let res = check_all_combis(&keys, 3);
    println!("Sum of all possible 3-key combinations: {res} ");

    let mut result: HashSet<usize> = HashSet::new();
    check_combis_digits_recurse(&keys, 4, &mut result, 0);
    let res2 = result.into_iter().sum::<usize>();
    println!("Sum of all combinations with max 4 digits: {res2} ");

    Ok(())
}

fn check_combis_digits_recurse(
    keys: &[Key],
    max_digits: usize,
    result: &mut HashSet<usize>,
    next: usize,
) {
    for key in keys {
        let res = key.apply(next);
        if !result.contains(&res) && format!("{res}").chars().count() <= max_digits {
            result.insert(res);
            check_combis_digits_recurse(keys, max_digits, result, res);
        }
    }
}

fn check_all_combis(keys: &[Key], max_presses: usize) -> usize {
    let mut result: HashSet<usize> = HashSet::new();
    let mut cur_pressed = vec![0_usize; max_presses];

    let cur_pressed_keys = cur_pressed.iter().map(|v| keys[*v]).collect::<Vec<Key>>();
    let res = run_presses(&cur_pressed_keys, None);
    result.insert(res);

    while let Some(()) = inc_pres(&mut cur_pressed, keys) {
        let cur_pressed_keys = cur_pressed.iter().map(|v| keys[*v]).collect::<Vec<Key>>();
        let res = run_presses(&cur_pressed_keys, None);
        result.insert(res);
    }

    // Input is an index pointing to the currently pressed key in possible_keys
    fn inc_pres(input: &mut [usize], possible_keys: &[Key]) -> Option<()> {
        // e.g. in the puzzle 3
        let possible_keys_len = possible_keys.len();
        for key in input {
            *key += 1;
            if *key >= possible_keys_len {
                *key = 0;
                continue;
            } else {
                return Some(());
            }
        }
        None
    }

    result.iter().sum::<usize>()
}

fn run_presses(keys: &[Key], max_digits: Option<usize>) -> usize {
    keys.iter().fold(0, |prev, v| {
        let next_candidate = v.apply(prev);
        if max_digits.is_none() {
            return next_candidate;
        }
        if format!("{next_candidate}").chars().count() > max_digits.unwrap() {
            prev
        } else {
            next_candidate
        }
    })
}

#[derive(Debug, Clone, Copy)]
enum Key {
    Null,
    App(usize),
    Mul(usize),
    Div(usize),
    Rep(char, char),
    Oct,
    Bksp,
}

impl Key {
    fn parse(input: &str) -> Result<Self> {
        let input = input.trim().trim_start_matches('[').trim_end_matches(']');
        let input_chars: Vec<char> = input.chars().collect();
        if input_chars.len() == 1 {
            return Ok(Self::App(input.parse()?));
        }
        match input_chars[0] {
            '*' => Ok(Self::Mul(input[1..].parse()?)),
            '/' => Ok(Self::Div(input[1..].parse()?)),
            'o' => Ok(Self::Oct),
            'b' => Ok(Self::Bksp),
            v => Ok(Self::Rep(v, input_chars[3])),
        }
    }
    fn apply(&self, input: usize) -> usize {
        match self {
            App(v) => input * 10 + v,
            Mul(v) => input * v,
            Div(v) => input / v,
            Rep(v1, v2) => {
                let input: Vec<char> = format!("{input}").chars().collect();
                let res: usize = input
                    .iter()
                    .map(|v| if v == v1 { v2 } else { v })
                    .collect::<String>()
                    .parse()
                    .unwrap();
                res
            }
            // NOTE: Perhaps this is also possible without allocating on the heap?
            Oct => format!("{input:o}").parse().unwrap(),
            Bksp => {
                let rev_chars: Vec<char> = format!("{input}").chars().collect();
                let rev_char_len = rev_chars.len();
                if rev_char_len == 1 {
                    return 0;
                }
                let new_chars = &rev_chars[0..rev_char_len - 1];
                new_chars.iter().collect::<String>().parse().unwrap()
            }
            Null => input,
        }
    }
}
