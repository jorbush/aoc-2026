use std::collections::{HashMap, HashSet};

fn parse_input(file: &str) -> Vec<String> {
    let contents = std::fs::read_to_string(file).unwrap();
    contents.lines().map(String::from).collect()
}

fn display_instructions(instructions: &[String]) {
    for (i, instruction) in instructions.iter().enumerate() {
        println!("{:2}: {}", i, instruction);
    }
}

fn get_the_light_most_connected(lights_conn: &HashMap<u32, Vec<u32>>) -> u32 {
    let mut current_layer: Vec<u32> = lights_conn
        .iter()
        .filter(|(_, connected_lights)| connected_lights.len() < 4)
        .map(|(light, _)| *light)
        .collect();
    let mut visited: HashSet<u32> = current_layer.iter().copied().collect();
    let mut last_layer: Vec<u32> = Vec::new();
    while !current_layer.is_empty() {
        last_layer = current_layer.clone();
        let mut next_layer = Vec::new();
        println!("\nCurrent layer: {:?}", current_layer);
        for light in &current_layer {
            for &connected_light in &lights_conn[light] {
                if visited.contains(&connected_light) {
                    continue;
                }
                println!("light: {}, connected: {:?}", light, connected_light);
                visited.insert(connected_light);
                next_layer.push(connected_light);
            }
        }
        println!("Next layer: {:?}", next_layer);
        current_layer = next_layer;
    }
    last_layer[0]
}

fn display_lights_conn(lights_conn: &HashMap<u32, Vec<u32>>) {
    // 4--9--2
    // |  |  |
    // 1--6--5
    // |  |  |
    // 3--8--7
    todo!()
}

fn get_middle_light(instructions: &[String]) -> u32 {
    let mut lights_conn: HashMap<u32, Vec<u32>> = HashMap::new();
    for instruction in instructions {
        let (current_light, connected_lights) = instruction.split_once('-').unwrap();
        let lights_connected = connected_lights.split(',').collect::<Vec<_>>();
        let lights_connected: Vec<u32> = lights_connected
            .iter()
            .map(|l| l.parse().unwrap())
            .collect();
        println!("{} -> {:?}", current_light, lights_connected);
        lights_conn
            .entry(current_light.parse().unwrap())
            .or_default()
            .extend(&lights_connected);
        for light in lights_connected {
            lights_conn
                .entry(light)
                .or_default()
                .push(current_light.parse().unwrap());
        }
    }
    println!("{:?}", lights_conn);
    get_the_light_most_connected(&lights_conn)
}

fn get_coords_from_light_id(
    instructions: &[String],
    lights_initial_coords: &HashMap<u32, (u32, u32)>,
    light_id: u32,
) -> (u32, u32) {
    (0, 0)
}

fn main() {
    let instructions: Vec<String> = parse_input("data/input.txt");
    display_instructions(&instructions);
    println!("Answer 1: {:?}", get_middle_light(&instructions));
    let lights_initial_coords: HashMap<u32, (u32, u32)> =
        HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);
    println!(
        "Answer 2: {:?}",
        get_coords_from_light_id(&instructions, &lights_initial_coords, 2026)
    );
}

#[test]
fn test_example_parse_input() {
    let barcodes: Vec<String> = parse_input("data/example.txt");
    // 7-8
    // 6-9,8
    // 1-4,6
    // 5-7,6,2
    // 9-2,4
    // 3-1
    // 8-3
    assert_eq!(barcodes[0], "7-8");
    assert_eq!(barcodes[1], "6-9,8");
    assert_eq!(barcodes[2], "1-4,6");
    assert_eq!(barcodes[3], "5-7,6,2");
    assert_eq!(barcodes[4], "9-2,4");
    assert_eq!(barcodes[5], "3-1");
    assert_eq!(barcodes[6], "8-3");
}

#[test]
fn test_get_middle_light() {
    let instructions: Vec<String> = parse_input("data/example.txt");
    assert_eq!(get_middle_light(&instructions), 6);
}

#[test]
fn test_get_coords_from_light_id() {
    let instructions: Vec<String> = parse_input("data/example.txt");
    let lights_initial_coords: HashMap<u32, (u32, u32)> =
        HashMap::from([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]);
    assert_eq!(
        get_coords_from_light_id(&instructions, &lights_initial_coords, 7),
        (12, 22)
    );
}
