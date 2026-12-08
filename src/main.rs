use std::fs;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Result};
use std::collections::HashMap;
mod day1;
mod day2;
mod day3;



fn main() -> Result<()> {
    // let _ = day1::day1();
    // let _ = day2::day2();
    let _ = day3::day3();
    Ok(())
}

