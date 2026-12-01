use std::{
    collections::{
        BinaryHeap, HashMap
    },
    cmp::Reverse,
    fs
};

fn main() {
    let mut candy_map: HashMap<i32, i32> = HashMap::new();
    let contents = fs::read_to_string("ids.txt").expect("Can't read");

    let candies: Vec<i32> = contents
        .lines()
        .map(|candy| candy.trim().parse().expect("Not candy :<"))
        .collect();

    for &candy in candies.iter() {
        candy_map.entry(candy)
            .and_modify(|v| *v += 1)
            .or_insert(1);
    }

    let mut bessie_candies = BinaryHeap::new();
    let mut awsie_candies = BinaryHeap::new();

    for (&candy, &candycount) in candy_map.iter() {
        bessie_candies.push((candycount, candy));
        awsie_candies.push(Reverse((candycount, candy)));
    }

    let mut big_product = 1;
    let mut niche_product = 1;

    for _i in 0..3 {
        if let Some((_, candy)) = bessie_candies.pop() {
            big_product *= candy;
        }
        if let Some(Reverse((_, candy))) = awsie_candies.pop() {
            niche_product *= candy;
        }
    }

    println!("Beeg: {}, Smol: {}", big_product, niche_product);
}
