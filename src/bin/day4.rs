use anyhow::Result;
use std::io::BufRead;

fn main() -> Result<()> {
    let buf = lib::get_input(4)?;
    let mut sum_mul_lines = 0;
    'o: for l in buf.lines() {
        let line = str_to_vec(&l?);

        // Check if all chars are the same, so we could return early
        let first = line[0];
        if line.iter().all(|v| v == &first) {
            //println!("{line:?}, 1");
            sum_mul_lines += 1;
            continue 'o;
        }

        // Now we check for increasingly large patterns/slices to match
        for i in 1..=line.len() {
            if check_pattern(&line, &line[0..i]) {
                //println!("{line:?}, {i}");
                sum_mul_lines += i;
                continue 'o;
            }
        }
    }

    let mut sum_one_line = 0;

    let buf = lib::get_input(4)?;
    let in_vec = buf
        .lines()
        .map(|v| v.unwrap_or_default())
        .collect::<Vec<_>>();
    let one_line = in_vec.concat();
    let input = str_to_vec(&one_line);
    for i in 1..=input.len() {
        if check_pattern(&input, &input[0..i]) {
            //println!("{input:?}, {i}");
            sum_one_line += i;
            break;
        }
    }

    println!("Sum of least instructions, multiple lines: {sum_mul_lines}");
    println!("Sum of least instructions, one line: {sum_one_line}");
    Ok(())
}

fn str_to_vec(input: &str) -> Vec<Option<char>> {
    let mut line: Vec<Option<char>> = vec![];
    for char in input.chars() {
        line.push(match char {
            'r' | 'o' | 'y' | 'g' | 'b' | 'v' => Some(char),
            '?' => None,
            _ => unreachable!(),
        })
    }
    line
}

fn check_pattern(line: &[Option<char>], pattern: &[Option<char>]) -> bool {
    let mut pattern = Vec::from(pattern);
    let pattern_len = pattern.len();

    // Check each char with the corresponding pattern_char
    for (i, char) in line.iter().enumerate() {
        // Char is non, so it can be arbitrary
        if char.is_none() {
            continue;
        };

        let pattern_char = pattern.get_mut(i % pattern_len).unwrap();
        // If the char in the line is indeed some while the pattern_char is a wildcard (none),
        // we want to update the pattern
        if pattern_char.is_none() && char.is_some() {
            *pattern_char = Some((*char).unwrap());
            continue;
            // If the char just matches the pattern char, the all ir good and we continue to the
            // next iteration.
            // If not, we gotta break out and try the next-biggest
        };
        // This pattern def doesn't match
        if char != pattern_char {
            return false;
        }
    }
    true
}
