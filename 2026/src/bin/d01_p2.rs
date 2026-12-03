use std::collections::{BinaryHeap, HashMap};
use std::io;

fn main() {
    let mut counts: HashMap<u64, i32> = HashMap::new();
    for line in io::stdin().lines() {
        let id: u64 = line.unwrap().parse().unwrap();
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut heap: BinaryHeap<(i32, u64)> =
        counts.into_iter().map(|(id, count)| (-count, id)).collect();
    let answer: u64 = (0..3).map(|_| heap.pop().unwrap().1).product();
    println!("{}", answer);
}
