use anyhow::Result;
use std::io::BufRead;

fn main() -> Result<()> {
    let buf = lib::get_input(1)?;
    let mut map: Vec<(u64, u64)> = vec![];

    for l in buf.lines() {
        let l = l?;
        let n_in: u64 = l.parse()?;

        if let Some((_n, c)) = map.iter_mut().find(|(n, _c)| n == &n_in) {
            *c += 1;
        } else {
            let _ = map.push_mut((n_in, 1));
        }
    }

    map.sort_by_key(|(_nx, cx)| *cx);

    let most_common = map[map.len() - 3..map.len()]
        .iter()
        .fold(1, |prod, (n, _c)| prod * n);

    let least_common = map[0..3].iter().fold(1, |prod, (n, _c)| prod * n);

    println!("Product of 3 most common IDs: {most_common}");
    println!("Product of 3 least common IDs: {least_common}");

    Ok(())
}
