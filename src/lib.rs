use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Write, stdin, stdout},
    path::Path,
};

use anyhow::Result;
use rpassword::read_password_with_config;

pub fn get_input(day: usize) -> Result<impl BufRead> {
    let path = format!("./inputs/{day}.txt");
    let file = File::open(&path).or_else(|_| -> Result<File> {
        fs::create_dir_all("./inputs")?;
        download_inputs()?;
        Ok(File::open(&path)?)
    })?;

    let buf = BufReader::new(file);
    Ok(buf)
}

pub fn download_inputs() -> Result<()> {
    let mut stdin = BufReader::new(stdin()).lines();
    let mut root_url = String::from("https://adventofcode.com/");
    let pass_prompt_config = rpassword::ConfigBuilder::default()
        .password_feedback_mask('*')
        .build();

    print!("Enter AoC token: ");
    stdout().flush()?;
    let token = format!("session={}", read_password_with_config(pass_prompt_config)?);

    print!("Enter AoC year: ");
    stdout().flush()?;
    let year = stdin.next().unwrap()?;
    let _: u64 = year.trim().parse()?;
    root_url += year.to_string().trim();

    print!("Enter last day (e.g. 12): ");
    stdout().flush()?;
    let day = stdin.next().unwrap()?;
    let day = day.trim().parse()?;

    for i in 1..=day {
        let res = ureq::get(format!("{root_url}/day/{i}/input"))
            .header("Cookie", &token)
            .header("Accept", "text/html")
            .call()?
            .into_body()
            .read_to_string()?;
        let mut file = File::create(Path::new(format!("./inputs/{i}.txt").as_str()))?;
        file.write_all(res.as_bytes())?;
        file.flush()?;
        println!("Fetched {i}.txt");
    }

    Ok(())
}
