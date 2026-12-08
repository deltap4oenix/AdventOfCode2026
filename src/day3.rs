use std::fs;
use std::collections::HashSet;

#[derive(Debug)]
struct Square {
    upper_left: (usize, usize),
    // upper_right: (usize, usize),
    //lower_left: (usize, usize),
    lower_right: (usize, usize),
}

pub fn day3() -> std::io::Result<()> {
    // let file_contents = fs::read_to_string("day3-test-data.txt");
    // let file_contents = fs::read_to_string("day3-test-data-2.txt");
    let file_contents = fs::read_to_string("day3-data.txt")?;
    
    let contents_grid: Vec<Vec<char>> = file_contents
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    // debug statments to ensure the file is loaded appropriately
    // at this point:
    // println!("grid[0][2] = {}", contents_grid[0][2]);
    // println!("rows = {}, cols = {}", contents_grid.len(), contents_grid[0].len());
    
    let result = locate_squares(&contents_grid);

    println!("Squares found: {}", result.len());
    for square in &result {
        println!(" {:?}", square);
    }

    Ok(())
}


fn locate_squares(contents_grid: &Vec<Vec<char>>) -> Vec<Square> {
    
    let row_count = contents_grid.len();
    let column_count = contents_grid[0].len();
    let identifier = '#';
    let mut squares = Vec::new();

    let mut hashes: HashSet<(usize, usize)> = HashSet::new();
    for row in 0..row_count {
        for column in 0..column_count {
            if contents_grid[row][column] == identifier {
                hashes.insert((row,column));
            }
        }
    }
    
    let findings: Vec<(usize, usize)> = hashes
        .iter()
        .copied()
        .collect();

    for &(row1, col1) in &findings {
        for &(row2, col2) in &findings {
            if row1 >= row2 || col1 >= col2 {
                continue;
            }
            
            // The squares need to be perfect so
            // I need to compre their width/height
            let width = col2 - col1;
            let height = row2 - row1;
            if width != height{
                continue
            }

            let upper_right = (row1, col2);
            let lower_left = (row2, col1);
            if hashes.contains(&upper_right) && hashes.contains(&lower_left) {
                squares.push(Square {
                    upper_left: (row1, col1),
                    lower_right: (row2, col2),
                });
            }
        }
    }

    squares
}
