fn parse_input(file: &str) -> Vec<Vec<char>> {
    let contents = std::fs::read_to_string(file).unwrap();
    let lines: Vec<&str> = contents.lines().collect();
    println!("lines: {:?}", lines);
    lines.iter().map(|s| s.chars().collect()).collect()
}

fn display_map(map: &Vec<Vec<char>>) {
    for row in map {
        for cell in row {
            print!("{}", cell);
        }
        println!();
    }
}

fn count_squares(map: Vec<Vec<char>>) -> u32 {
    let mut num = 0;
    for (y, row) in map.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            // print!("{}", cell);
            if *cell == '#' {
                let max_size = row.len() - x - 1;
                // println!("max_size: {}", max_size);
                for size in 1..=max_size {
                    // println!("size: {}", size);
                    if y + size >= map.len() {
                        continue;
                    }
                    let right_top = map[y][x + size];
                    let bottom_left = map[y + size][x];
                    let bottom_right = map[y + size][x + size];
                    // println!(
                    //     "right_top: {}, bottom_left: {}, bottom_right: {}",
                    //     right_top, bottom_left, bottom_right
                    // );
                    if right_top == '#' && bottom_left == '#' && bottom_right == '#' {
                        num += 1
                    }
                }
            }
        }
    }
    num
}

fn is_tree(map: &[Vec<char>], x: isize, y: isize) -> bool {
    if x < 0 || y < 0 {
        return false;
    }
    let (x, y) = (x as usize, y as usize);
    map.get(y).and_then(|row| row.get(x)) == Some(&'#')
}

fn count_squares_with_rotation(map: Vec<Vec<char>>) -> u32 {
    let mut num = 0;
    for (y, row) in map.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            // println!("cell: [{}] position: ({},{})", cell, x, y);
            if *cell == '#' {
                let max_size = row.len() - x - 1;
                let (x, y) = (x as isize, y as isize);
                for size_x in 1..=max_size as isize {
                    for size_y in 0..=map.len() as isize {
                        if y + size_y >= map.len() as isize || x + size_x >= map.len() as isize {
                            continue;
                        }
                        let right_top_tree = is_tree(&map, x + size_x, y + size_y);
                        let bottom_left_tree = is_tree(&map, x - size_y, y + size_x);
                        let bottom_right_tree =
                            is_tree(&map, x + size_x - size_y, y + size_y + size_x);
                        // println!(
                        //     "right_top: {}, bottom_left: {}, bottom_right: {}",
                        //     right_top_tree, bottom_left_tree, bottom_right_tree
                        // );
                        if right_top_tree && bottom_left_tree && bottom_right_tree {
                            num += 1;
                        }
                    }
                }
            }
        }
    }
    num
}

fn main() {
    let trees_map: Vec<Vec<char>> = parse_input("data/input.txt");
    // println!("trees_map:");
    display_map(&trees_map);
    println!("Answer 1: {:?}", count_squares(trees_map.clone()));
    println!(
        "Answer 2: {:?}",
        count_squares_with_rotation(trees_map.clone())
    );
}

#[test]
fn test_parse_input_small_map_1() {
    let map_1: Vec<Vec<char>> = parse_input("data/small_map_1.txt");
    // #...#
    // .....
    // .....
    // .....
    // #...#
    let expected_map_1: Vec<Vec<char>> = vec![
        vec!['#', '.', '.', '.', '#'],
        vec!['.', '.', '.', '.', '.'],
        vec!['.', '.', '.', '.', '.'],
        vec!['.', '.', '.', '.', '.'],
        vec!['#', '.', '.', '.', '#'],
    ];
    assert_eq!(map_1, expected_map_1);
}

#[test]
fn test_parse_input_small_map_2() {
    let map_2: Vec<Vec<char>> = parse_input("data/small_map_2.txt");
    // .#..#
    // .....
    // .....
    // .#..#
    // .....
    let expected_map_2: Vec<Vec<char>> = vec![
        vec!['.', '#', '.', '.', '#'],
        vec!['.', '.', '.', '.', '.'],
        vec!['.', '.', '.', '.', '.'],
        vec!['.', '#', '.', '.', '#'],
        vec!['.', '.', '.', '.', '.'],
    ];
    assert_eq!(map_2, expected_map_2);
}

#[test]
fn test_parse_input_small_map_3() {
    let map_3: Vec<Vec<char>> = parse_input("data/small_map_3.txt");
    // .....
    // .....
    // .##..
    // .##..
    // .....
    let expected_map_3: Vec<Vec<char>> = vec![
        vec!['.', '.', '.', '.', '.'],
        vec!['.', '.', '.', '.', '.'],
        vec!['.', '#', '#', '.', '.'],
        vec!['.', '#', '#', '.', '.'],
        vec!['.', '.', '.', '.', '.'],
    ];
    assert_eq!(map_3, expected_map_3);
}

#[test]
fn test_parse_input_small_map_4() {
    let map_4: Vec<Vec<char>> = parse_input("data/small_map_4.txt");
    // #.###
    // .##.#
    // ##.##
    // .#.#.
    // .##.#
    let expected_map_4: Vec<Vec<char>> = vec![
        vec!['#', '.', '#', '#', '#'],
        vec!['.', '#', '#', '.', '#'],
        vec!['#', '#', '.', '#', '#'],
        vec!['.', '#', '.', '#', '.'],
        vec!['.', '#', '#', '.', '#'],
    ];
    assert_eq!(map_4, expected_map_4);
}

#[test]
fn test_parse_input_small_map_5() {
    let map_5: Vec<Vec<char>> = parse_input("data/small_map_5.txt");
    // #..#
    // .##.
    // .##.
    // #..#
    let expected_map_5: Vec<Vec<char>> = vec![
        vec!['#', '.', '.', '#'],
        vec!['.', '#', '#', '.'],
        vec!['.', '#', '#', '.'],
        vec!['#', '.', '.', '#'],
    ];
    assert_eq!(map_5, expected_map_5);
}

#[test]
fn test_parse_input_small_map_6() {
    let map_6: Vec<Vec<char>> = parse_input("data/small_map_6.txt");
    // #...#
    // .....
    // ..#.#
    // .....
    // #.#.#
    let expected_map_6: Vec<Vec<char>> = vec![
        vec!['#', '.', '.', '.', '#'],
        vec!['.', '.', '.', '.', '.'],
        vec!['.', '.', '#', '.', '#'],
        vec!['.', '.', '.', '.', '.'],
        vec!['#', '.', '#', '.', '#'],
    ];
    assert_eq!(map_6, expected_map_6);
}

#[test]
fn test_parse_input_small_map_7() {
    let map_7: Vec<Vec<char>> = parse_input("data/small_map_7.txt");
    // #...#..
    // .......
    // ..#...#
    // .......
    // #...#..
    // .......
    // ..#...#
    let expected_map_7: Vec<Vec<char>> = vec![
        vec!['#', '.', '.', '.', '#', '.', '.'],
        vec!['.', '.', '.', '.', '.', '.', '.'],
        vec!['.', '.', '#', '.', '.', '.', '#'],
        vec!['.', '.', '.', '.', '.', '.', '.'],
        vec!['#', '.', '.', '.', '#', '.', '.'],
        vec!['.', '.', '.', '.', '.', '.', '.'],
        vec!['.', '.', '#', '.', '.', '.', '#'],
    ];
    assert_eq!(map_7, expected_map_7);
}

#[test]
fn test_parse_input_small_map_8() {
    let map_8: Vec<Vec<char>> = parse_input("data/small_map_8.txt");
    // .##..
    // .##.#
    // .....
    // #.##.
    // ..##.
    let expected_map_8: Vec<Vec<char>> = vec![
        vec!['.', '#', '#', '.', '.'],
        vec!['.', '#', '#', '.', '#'],
        vec!['.', '.', '.', '.', '.'],
        vec!['#', '.', '#', '#', '.'],
        vec!['.', '.', '#', '#', '.'],
    ];
    assert_eq!(map_8, expected_map_8);
}

#[test]
fn test_parse_input_rotation_map_1() {
    let map_1: Vec<Vec<char>> = parse_input("data/rotation_map_1.txt");
    // #...#
    // .....
    // .....
    // .....
    // #...#
    let expected_map_1: Vec<Vec<char>> = vec![
        vec!['#', '.', '.', '.', '#'],
        vec!['.', '.', '.', '.', '.'],
        vec!['.', '.', '.', '.', '.'],
        vec!['.', '.', '.', '.', '.'],
        vec!['#', '.', '.', '.', '#'],
    ];
    assert_eq!(map_1, expected_map_1);
}

#[test]
fn test_parse_input_small_map_5_squares() {
    let map_5: Vec<Vec<char>> = parse_input("data/small_map_5_squares.txt");
    // #.#.#
    // .....
    // #.#.#
    // .....
    // #.#.#
    let expected_map_5: Vec<Vec<char>> = vec![
        vec!['#', '.', '#', '.', '#'],
        vec!['.', '.', '.', '.', '.'],
        vec!['#', '.', '#', '.', '#'],
        vec!['.', '.', '.', '.', '.'],
        vec!['#', '.', '#', '.', '#'],
    ];
    assert_eq!(map_5, expected_map_5);
}

#[test]
fn test_parse_input_small_map_30_squares() {
    let map_30: Vec<Vec<char>> = parse_input("data/small_map_30_squares.txt");
    // #####
    // #####
    // #####
    // #####
    // #####
    let expected_map_30: Vec<Vec<char>> = vec![
        vec!['#', '#', '#', '#', '#'],
        vec!['#', '#', '#', '#', '#'],
        vec!['#', '#', '#', '#', '#'],
        vec!['#', '#', '#', '#', '#'],
        vec!['#', '#', '#', '#', '#'],
    ];
    assert_eq!(map_30, expected_map_30);
}

#[test]
fn test_count_squares_small_map_1() {
    let map_1: Vec<Vec<char>> = parse_input("data/small_map_1.txt");
    let count = count_squares(map_1);
    assert_eq!(count, 1);
}

#[test]
fn test_count_squares_small_map_2() {
    let map_2: Vec<Vec<char>> = parse_input("data/small_map_2.txt");
    let count = count_squares(map_2);
    assert_eq!(count, 1);
}

#[test]
fn test_count_squares_small_map_3() {
    let map_3: Vec<Vec<char>> = parse_input("data/small_map_3.txt");
    let count = count_squares(map_3);
    assert_eq!(count, 1);
}

#[test]
fn test_count_squares_small_map_4() {
    let map_4: Vec<Vec<char>> = parse_input("data/small_map_4.txt");
    let count = count_squares(map_4);
    assert_eq!(count, 1);
}

#[test]
fn test_count_squares_small_map_5() {
    let map_5: Vec<Vec<char>> = parse_input("data/small_map_5.txt");
    let count = count_squares(map_5);
    assert_eq!(count, 2);
}

#[test]
fn test_count_squares_small_map_6() {
    let map_6: Vec<Vec<char>> = parse_input("data/small_map_6.txt");
    let count = count_squares(map_6);
    assert_eq!(count, 2);
}

#[test]
fn test_count_squares_small_map_7() {
    let map_7: Vec<Vec<char>> = parse_input("data/small_map_7.txt");
    let count = count_squares(map_7);
    assert_eq!(count, 2);
}

#[test]
fn test_count_squares_small_map_8() {
    let map_8: Vec<Vec<char>> = parse_input("data/small_map_8.txt");
    let count = count_squares(map_8);
    assert_eq!(count, 2);
}

#[test]
fn test_count_squares_5_squares_map() {
    let map_5_squares: Vec<Vec<char>> = parse_input("data/small_map_5_squares.txt");
    let count = count_squares(map_5_squares);
    assert_eq!(count, 5);
}

#[test]
fn test_count_squares_30_squares_map() {
    let map_30_squares: Vec<Vec<char>> = parse_input("data/small_map_30_squares.txt");
    let count = count_squares(map_30_squares);
    assert_eq!(count, 30);
}

#[test]
fn test_count_squares_rotation_map_1() {
    let map_1: Vec<Vec<char>> = parse_input("data/rotation_map_1.txt");
    let count = count_squares_with_rotation(map_1);
    assert_eq!(count, 1);
}

#[test]
fn test_count_squares_rotation_map_2() {
    let map_2: Vec<Vec<char>> = parse_input("data/rotation_map_2.txt");
    let count = count_squares_with_rotation(map_2);
    assert_eq!(count, 1);
}

#[test]
fn test_count_squares_rotation_map_3() {
    let map_3: Vec<Vec<char>> = parse_input("data/rotation_map_3.txt");
    let count = count_squares_with_rotation(map_3);
    assert_eq!(count, 1);
}

#[test]
fn test_count_squares_rotation_map_4() {
    let map_4: Vec<Vec<char>> = parse_input("data/rotation_map_4.txt");
    let count = count_squares_with_rotation(map_4);
    assert_eq!(count, 1);
}

#[test]
fn test_count_squares_rotation_map_5() {
    let map_5: Vec<Vec<char>> = parse_input("data/rotation_map_5.txt");
    let count = count_squares_with_rotation(map_5);
    assert_eq!(count, 6);
}

#[test]
fn test_count_squares_rotation_map_6() {
    let map_6: Vec<Vec<char>> = parse_input("data/rotation_map_6.txt");
    let count = count_squares_with_rotation(map_6);
    assert_eq!(count, 6);
}

#[test]
fn test_count_squares_rotation_map_7() {
    let map_7: Vec<Vec<char>> = parse_input("data/rotation_map_7.txt");
    let count = count_squares_with_rotation(map_7);
    assert_eq!(count, 5);
}

#[test]
fn test_count_squares_rotation_map_8() {
    let map_8: Vec<Vec<char>> = parse_input("data/rotation_map_8.txt");
    let count = count_squares_with_rotation(map_8);
    assert_eq!(count, 196);
}
