use std::{
    collections::{
        HashMap,
        HashSet,
        VecDeque
        // LinkedList
    },
    fs
};

fn main() {
    let mut instructions: HashMap<i32, HashSet<i32>> = fs::read_to_string("manual.txt")
        .expect("Couldn't read")
        .lines()
        .map(process)
        .collect();

    unite(&mut instructions);

    let mut edges: HashMap<i32, HashSet<i32>> = HashMap::new();

    for (key, value) in &instructions {
        if value.len() == 2 {
            edges.insert(*key, value.clone());
        }

        if *key == 1 {
            println!("{:?} {:?}", key, value);
        }
    }

    // let ans1 = part1(&instructions, &edges);
    // println!("{:?}", ans1);
}

fn part1(
    instructions: &HashMap<i32, HashSet<i32>>,
    corners: &HashMap<i32, HashSet<i32>>
    ) -> Option<i32> 
{
    for &node in instructions.keys() {
        if !corners.contains_key(&node) {
            let mut scores: Vec<Option<usize>> = Vec::new();
            for &corner_node in corners.keys() {
                scores.push(bfs(node, instructions, corner_node));
            }

            if scores.iter().all(|x| *x == scores[0]) {
                return Some(node);
            }
        }
    }

    None
}

fn unite(instructions: &mut HashMap<i32, HashSet<i32>>) {
    let instructions_clone = instructions.clone();

    for (node, edges) in instructions_clone {
        for edge in edges {
            instructions.entry(edge).or_default().insert(node);
        }
    }
}

fn bfs(
    start: i32, 
    graph: &HashMap<i32, HashSet<i32>>, 
    edge: i32
    ) -> Option<usize> {
    if start == edge {
        return Some(0);
    }
    let mut queue: VecDeque<i32> = VecDeque::new();
    let mut dist: HashMap<i32, usize> = HashMap::new();



    dist.insert(start, 0);
    queue.push_back(start);

    while let Some(node) = queue.pop_front() {
        let d = dist[&node];
        if let Some(neighbors) = graph.get(&node) {
            for &neighbor in neighbors {
                if !dist.contains_key(&neighbor) {
                    dist.insert(neighbor, d + 1);
                    if neighbor == edge {
                        return Some(d + 1);
                    }
                    queue.push_back(neighbor);
                }
            }
        }
    }

    None
}


fn process(raw: &str) -> (i32, HashSet<i32>) {
    let (node, edges) = raw.split_once('-').unwrap();

    let node: i32 = node.trim().parse().unwrap();
    let values: HashSet<i32> = edges
        .split(',')
        .map(|v| v.trim().parse().unwrap())
        .collect();

    (node, values)
}
