use std::fs;

pub fn day2() {
    let pattern = "roygbv";
    let pattern_len = pattern.len() as i32;
    let mut distance: i32 = 0;
    let mut last_position: i32 = 0;
    // let program = "obbvb";
    let program = fs::read_to_string("day2-data.txt")
        .expect("File was not able to be read");

    for char in program.chars() {
        if let Some(found_char) = pattern.find(char) {
            let position = found_char as i32;
            let mut step = (position - last_position).rem_euclid(pattern_len);
            if step == 0 {
                step = pattern_len;
            }
            distance += step;
            last_position = position;
        }
    }
    
    println!("total distance traveled: {distance}");
}
