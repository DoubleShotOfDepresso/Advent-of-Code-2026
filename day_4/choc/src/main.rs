// use std::fs;

fn main() {
    // let raws = fs::read_to_string("barcodes.txt");
    // let instructions = raws.lines();
    let instruction: String = "rgbrgrgb".to_string();

    // for instruction in instructions.iter() {
    //
    // }

    let ans = find_shortest_pattern(instruction);
    println!("{}", ans);
}

fn find_shortest_pattern(instructions: String) -> i32 {

}
