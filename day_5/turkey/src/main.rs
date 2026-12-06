use std::{
    collections::{
        HashSet,
        VecDeque
    },
    fs
};

const LIMIT: i32 = 10_000;

fn main() {
    let mut buttons: Vec<String> = fs::read_to_string("buttons.txt")
        .expect("Can't read file")
        .split_whitespace()
        .map(String::from)
        .collect();
    buttons.push(String::from(""));

    let mut sum_list: HashSet<i32> = HashSet::new();

    for cmd1 in &buttons {
        for cmd2 in &buttons {
            for cmd3 in &buttons {
                sum_list.insert(execute_command(
                        execute_command(
                            execute_command(0, cmd1), cmd2), cmd3));
            }
        }
    }

    let total: i32 = sum_list.iter().sum();

    println!("{total}");

    let part2: i32 = bfs(buttons);
    println!("{part2}");
}

fn bfs(buttons: Vec<String>) -> i32 {
    let mut queue: VecDeque<i32> = VecDeque::from(vec![0]);
    let mut visited: HashSet<i32> = HashSet::from([0]);

    while let Some(curr) = queue.pop_front() {
        for cmd in &buttons {
            let neighbor: i32 = execute_command(curr, cmd);
            if neighbor < LIMIT && visited.insert(neighbor) {
                queue.push_back(neighbor);
            }
        }
    }

    visited.iter().sum()
}

fn execute_command(v: i32, cmd_untrimmed: &str) -> i32 {
    let cmd = cmd_untrimmed.trim_start_matches('[').trim_end_matches(']');

    match cmd {
        "oct" => format!("{:o}", v).parse().unwrap(),
        "bksp" => v / 10,
        _ if cmd.starts_with('*') => v * cmd[1..].parse::<i32>().unwrap(),
        _ if cmd.starts_with('/') => v / cmd[1..].parse::<i32>().unwrap(),
        _ if cmd.contains("->") => {
            let (from, to) = cmd.split_once("->").unwrap();
            v.to_string().replace(from, to).parse().unwrap()
        }
        _ => (v.to_string() + cmd).parse().unwrap(),
    }
}
