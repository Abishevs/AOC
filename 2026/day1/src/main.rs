use std::io::{self, Read};
use std::collections::HashMap;

fn main() {
    let mut input = String::new();

    io::stdin().read_to_string(&mut input).unwrap();

    let numbers: Vec<i32> = input
        .lines()
        .map(|line| line.parse::<i32>().unwrap())
        .collect();

    // println!("{:?}", numbers);
    let mut counts = HashMap::new();

    for num in numbers {
        *counts.entry(num).or_insert(0) += 1;
    }
    // println!("HashMap: {counts:?}");

    let mut common_values: Vec<_> = counts.iter().collect();

    common_values.sort_by(|a, b| b.1.cmp(a.1));

    let three_common: Vec<_> = common_values.iter().take(3).collect();

    // println!("Top three common tuples {:?}", three_common);

    let res: i32 = three_common
        .iter()
        .map(|(num, _)| **num)
        .product();

    println!("Part1: {res}");

    let three_least_common: Vec<_> = common_values.iter().rev().take(3).collect();
    let res_part2: i32 = three_least_common
        .iter()
        .map(|(num, _)| **num)
        .product();

    println!("Part2: {res_part2}");
}
