use {
    std::{
        collections::HashMap,
        fs,
        cmp::Reverse
    }
};


fn main() {
    let mut instruction_list = read_instructions("instructions.txt");
    //part 1
    calculate(&instruction_list);

    //part 2
    instruction_list.sort_by_key(|ins| (ins != "r", Reverse(position(ins))));
    calculate(&instruction_list);
}

fn calculate(instruction_list: &[String]) {
    let distance_map: HashMap<(String, String), i32> = preanut();
    let mut distance_travelled: i32 = 0;
    let mut current: String = "r".to_string();

    for instruction in instruction_list {
        distance_travelled += distance_map.get(&(current, instruction.clone())).unwrap();
        current = instruction.to_string();
    }

    println!("{distance_travelled}");
}


fn position(waypoint: &str) -> i32 {
    match waypoint {
        "r" => return 0,
        "o" => return 1,
        "y" => return 2,
        "g" => return 3,
        "b" => return 4,
        "v" => return 5,
        _ => -1
    }
}

//read instruction file
fn read_instructions(file_name: &str) -> Vec<String> {
    let raw_instructions = fs::read_to_string(file_name).expect("Can't read");
    let raw_instructions = raw_instructions.trim();
    let mut iter_instructions: Vec<String> = Vec::new();

    for instruction in raw_instructions.chars() {
        iter_instructions.push(instruction.to_string());
    }

    return iter_instructions;
}

//precompute distance, yes this is a nut pun
fn preanut() -> HashMap<(String, String), i32> {
    let waypoints = ["r", "o", "y", "g", "b" , "v"];
    let mut distance: HashMap<(String, String), i32> = HashMap::new();

    for start in waypoints {
        for end in waypoints {
            let dif = if start == end {
                6
            } else {
                (position(end) - position(start)).rem_euclid(6)
            };
            distance.insert((start.to_string(), end.to_string()), dif);
        }
    }

    distance
}
