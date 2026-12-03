use std::fs;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Result};
use std::collections::HashMap;

pub fn day1() -> Result<()> {

    let file = File::open("day1-data.txt")?;
    let reader = BufReader::new(file);
    let mut number_counts = HashMap::new();

    let mut first = (String::new(), 0);
    let mut second = (String::new(), 0);
    let mut third =(String::new(), 0);

    for line in reader.lines() {
        let new_line = line?;
        let count = number_counts.entry(new_line.clone()).or_insert(0);
        *count += 1;

        if *count > first.1 {
            first = (new_line.clone(), *count);
        }
        else if *count <= first.1 && *count > second.1 {
            second = (new_line.clone(), *count);
        }
        else if *count <= second.1 && *count > third.1 {
            third = (new_line.clone(), *count);
        }
    }

    let answer = first.0.parse::<i32>().unwrap() * second.0.parse::<i32>().unwrap() * third.0.parse::<i32>().unwrap();

    println!("{:?}, {:?}, {:?}", first, second, third);

    println!("answer = {answer}");

    Ok(())
}
