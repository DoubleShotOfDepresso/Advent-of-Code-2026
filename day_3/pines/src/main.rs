use std::fs;

fn main() {
    let forest: Vec<Vec<char>> = listify();
    let square_count_1: i32 = count_squares_vert(forest.clone());
    let square_count_all: i32 = count_squares_all(forest.clone());

    println!("{square_count_1} {square_count_all}");
}

fn listify() -> Vec<Vec<char>> {
    let mut forest: Vec<Vec<char>> = Vec::new();
    let forest_raw = fs::read_to_string("trees.txt").expect("Can't read");
    
    for line in forest_raw.lines() {
        forest.push(line.chars().collect());
    }

    forest
}

fn count_squares_vert(forest: Vec<Vec<char>>) -> i32 {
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

fn forest_iterate(forest: Vec<Vec<char>>) -> Vec<(char, (i32, i32))> {
    let mut forest_iterable = Vec::new();
    
    for (y, line) in forest.iter().enumerate() {
        for (x, &tile) in line.iter().enumerate() {
            forest_iterable.push((tile, (x as i32, y as i32)));
        }
    }

    forest_iterable
}

fn count_squares_all(forest: Vec<Vec<char>>) -> i32 {
    let mut square_tally = 0; 
    let (width, height) = (forest[0].len() as i32, forest.len() as i32);

    for &(tile1, (x1, y1)) in forest_iterate(forest.clone()).iter() {
        if tile1 == '#' {
            for &(tile2, (x2, y2)) in forest_iterate(forest.clone()).iter() {
                if (x1, y1) == (x2, y2) {
                    continue;
                }
                let x_diff = x2 - x1;
                let y_diff = y2 - y1;
                let (x3, y3) = (x1 - y_diff, y1 + x_diff);
                let (x4, y4) = (x2 - y_diff, y2 + x_diff);

                if tile2 == '#' 
                    && 0 <= x3 && x3 < width
                    && 0 <= x4 && x4 < width
                    && 0 <= y3 && y3 < height
                    && 0 <= y4 && y4 < height
                {
                    if forest[y3 as usize][x3 as usize] == '#' && forest[y4 as usize][x4 as usize] == '#' {
                        square_tally += 1;
                    }
                }
            }
        }
    }
    square_tally / 4
}
