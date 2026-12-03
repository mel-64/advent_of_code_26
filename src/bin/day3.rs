use anyhow::{Result, anyhow};
use std::io::BufRead;

fn main() -> Result<()> {
    let mut buf = lib::get_input(3)?;

    let map = construct_map(&mut buf);

    let mut count = 0;
    let mut count_rot = 0;

    for (y, line) in map.iter().enumerate() {
        for (x, entry) in line.iter().enumerate() {
            if !entry {
                continue;
            }
            count += map_search_square(&map, (x, y));
            count_rot += map_search_square_rot(&map, (x, y));
        }
    }
    println!("Count non-rotated: {count}");
    println!("Count rotated: {count_rot}");
    println!("Total: {}", count + count_rot);

    Ok(())
}

fn map_search_square_rot(map: &[Vec<bool>], pos: (usize, usize)) -> usize {
    let mut count = 0;
    let (first_x, first_y) = pos;
    for (second_y, line) in map.iter().enumerate().skip(first_y + 1) {
        for (second_x, entry) in line.iter().enumerate().skip(first_x + 1) {
            if !entry {
                continue;
            }

            if test_square(map, (first_x, first_y), (second_x, second_y)).is_ok() {
                count += 1;
            };
        }
    }
    count
}

fn test_square(
    map: &[Vec<bool>],
    first_point: (usize, usize),
    second_point: (usize, usize),
) -> Result<[(isize, isize); 4]> {
    let mut points: [(isize, isize); 4] = [(0, 0); 4];
    points[0] = (
        first_point.0.try_into().unwrap(),
        first_point.1.try_into().unwrap(),
    );
    points[1] = (
        second_point.0.try_into().unwrap(),
        second_point.1.try_into().unwrap(),
    );

    let offset: (isize, isize) = (points[1].0 - (points[0].0), points[1].1 - (points[0].1));

    points[2] = (points[0].0 - offset.1, points[0].1 + offset.0);
    validate_map_point(map, points[2])?;

    points[3] = (points[2].0 + offset.0, points[2].1 + offset.1);
    validate_map_point(map, points[3])?;

    Ok(points)
}

fn validate_map_point(map: &[Vec<bool>], point: (isize, isize)) -> Result<()> {
    let map_len: isize = map.first().unwrap().len().cast_signed();
    if point.0 < 0 || point.1 < 0 || point.0 >= map_len || point.1 >= map_len {
        return Err(anyhow!("Out of range"));
    }
    let (x, y): (usize, usize) = (point.0.try_into().unwrap(), point.1.try_into().unwrap());
    if !map[y][x] {
        return Err(anyhow!("Bool not true"));
    }
    Ok(())
}

fn map_search_square(map: &[Vec<bool>], pos: (usize, usize)) -> usize {
    let (x, y) = pos;
    let mut count = 0;
    let x_candidates: Vec<usize> = map
        .get(y)
        .unwrap()
        .iter()
        .enumerate()
        .filter_map(|(i, v)| match i > x && v == &true {
            true => Some(i),
            false => None,
        })
        .collect();

    for candidate in x_candidates {
        let square_len = candidate - x;
        let empty = vec![];
        let candidate_line = map.get(square_len + y).unwrap_or(&empty);
        if candidate_line.get(x) == Some(&true) && candidate_line.get(candidate) == Some(&true) {
            count += 1;
        }
    }
    count
}

fn construct_map(reader: &mut impl BufRead) -> Vec<Vec<bool>> {
    let mut iter = reader.lines();
    let mut map: Vec<Vec<bool>> = vec![];
    let mut line_n = 0;
    while let Some(Ok(line)) = iter.next() {
        map.push(vec![]);
        for char in line.chars() {
            map[line_n].push(match char {
                '#' => true,
                '.' => false,
                _ => unreachable!(),
            });
        }
        line_n += 1;
    }
    map
}
