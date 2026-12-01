use std::cmp::Reverse;
use std::collections::HashMap;

fn parse_input(file: &str) -> Vec<u32> {
    let contents = std::fs::read_to_string(file).unwrap();
    let lines: Vec<&str> = contents.lines().collect();
    // println!("lines: {:?}", lines);
    lines.iter().map(|s| s.parse().unwrap()).collect()
}

fn get_three_most_common(ids: &[u32]) -> Vec<u32> {
    let mut counts: HashMap<u32, usize> = HashMap::new();
    for &id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }
    let mut entries: Vec<(u32, usize)> = counts.into_iter().collect();
    entries.sort_unstable_by_key(|&(_, count)| Reverse(count));
    entries.truncate(3);
    println!("entries: {:?}", entries);
    entries.into_iter().map(|(x, _)| x).collect()
}

fn get_three_least_common(ids: &[u32]) -> Vec<u32> {
    let mut counts: HashMap<u32, usize> = HashMap::new();
    for &id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }
    let mut entries: Vec<(u32, usize)> = counts.into_iter().collect();
    entries.sort_unstable_by_key(|&(_, count)| count);
    entries.truncate(3);
    println!("entries: {:?}", entries);
    entries.into_iter().map(|(x, _)| x).collect()
}

fn multiply_vec(ids: &[u32]) -> u32 {
    ids.iter().product()
}

fn main() {
    let ids: Vec<u32> = parse_input("data/input.txt");
    // println!("{:?}", ids);
    let three_most_common = get_three_most_common(&ids);
    println!("three most common: {:?}", three_most_common);
    println!("Answer 1: {:?}", multiply_vec(&three_most_common));
    let three_least_common = get_three_least_common(&ids);
    println!("three least common: {:?}", three_least_common);
    println!("Answer 2: {:?}", multiply_vec(&three_least_common));
}

#[test]
fn test_example_three_most_common() {
    let ids: Vec<u32> = parse_input("data/example.txt");
    let mut three_most_common = get_three_most_common(&ids);
    three_most_common.sort();
    let mut expected = vec![76, 57, 43];
    expected.sort();
    assert_eq!(three_most_common, expected);
}

#[test]
fn test_example_multiply_vec() {
    let ids: Vec<u32> = parse_input("data/example.txt");
    let three_most_common = get_three_most_common(&ids);
    assert_eq!(multiply_vec(&three_most_common), 186276);
}

#[test]
fn test_example_three_least_common() {
    let ids: Vec<u32> = parse_input("data/example.txt");
    let mut three_least_common = get_three_least_common(&ids);
    three_least_common.sort();
    let mut expected = vec![45, 78, 55];
    expected.sort();
    assert_eq!(three_least_common, expected);
}

#[test]
fn test_example_multiply_vec_three_least_common() {
    let ids: Vec<u32> = parse_input("data/example.txt");
    let three_least_common = get_three_least_common(&ids);
    assert_eq!(multiply_vec(&three_least_common), 193050);
}
