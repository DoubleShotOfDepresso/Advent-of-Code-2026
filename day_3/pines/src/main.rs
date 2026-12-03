use std::fs;

fn main() {
    let forest: Vec<Vec<char>> = listify();
    let square_count: i32 = count_squares(forest);

    println!("{square_count}");
}

fn listify() -> Vec<Vec<char>> {
    let mut forest: Vec<Vec<char>> = Vec::new();
    let forest_raw = fs::read_to_string("trees.txt").expect("Can't read");
    
    for line in forest_raw.lines() {
        forest.push(line.chars().collect());
    }

    forest
}

fn count_squares(forest: Vec<Vec<char>>) -> i32 {
    let mut square_tally = 0;
    let width = forest[0].len();
    let height = forest.len();

    for (y, line) in forest.iter().enumerate() {
        for (x_start, &tile_start) in line.iter().enumerate() {
            if tile_start == '#' {
                for (offset, &tile_end) in line[x_start..width].iter().enumerate() {
                    if offset != 0 && tile_end == '#' {
                        let x_end = x_start + offset;
                        let bottom_y = y + offset;

                        if bottom_y < height
                            && forest[bottom_y][x_start] == '#' 
                            && forest[bottom_y][x_end] == '#'
                        {
                            square_tally += 1;
                        }
                    }
                }
            }
        }
    }

    square_tally
}
