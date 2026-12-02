use std::str::FromStr;

const WAYPOINTS_COLORS_NUM: u8 = 6;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

fn parse_waypoint(line: &char) -> Result<Waypoint, &str> {
    match line {
        'r' => Ok(Waypoint::Red),
        'o' => Ok(Waypoint::Orange),
        'y' => Ok(Waypoint::Yellow),
        'g' => Ok(Waypoint::Green),
        'b' => Ok(Waypoint::Blue),
        'v' => Ok(Waypoint::Violet),
        _ => Err("invalid color"),
    }
}

impl FromStr for Waypoint {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "r" => Ok(Waypoint::Red),
            "o" => Ok(Waypoint::Orange),
            "y" => Ok(Waypoint::Yellow),
            "g" => Ok(Waypoint::Green),
            "b" => Ok(Waypoint::Blue),
            "v" => Ok(Waypoint::Violet),
            _ => Err("invalid color"),
        }
    }
}

impl Waypoint {
    fn to_char(&self) -> char {
        match self {
            Waypoint::Red => 'r',
            Waypoint::Orange => 'o',
            Waypoint::Yellow => 'y',
            Waypoint::Green => 'g',
            Waypoint::Blue => 'b',
            Waypoint::Violet => 'v',
        }
    }

    fn get_position(&self) -> u8 {
        match self {
            Waypoint::Red => 0,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5,
        }
    }

    fn calculate_distance(&self, other: &Waypoint) -> u8 {
        // with WAYPOINTS_COLORS_NUM we avoid that the next position is negative, we can just go forward
        // with module we ensure the result is 0..5
        // and with "- 1" "+ 1" we avoid zero bc we want 1..6 being the last one the same position,
        // a circular layout shift
        (other.get_position() + WAYPOINTS_COLORS_NUM - self.get_position() - 1)
            % WAYPOINTS_COLORS_NUM
            + 1
    }
}

fn parse_input(file: &str) -> String {
    let contents = std::fs::read_to_string(file).unwrap();
    let lines: Vec<&str> = contents.lines().collect();
    //just one line
    lines.first().map(|s| s.to_string()).unwrap()
}

fn calculate_robot_distance(program: &str) -> u32 {
    let mut waypoints: Vec<Waypoint> = program
        .chars()
        .map(|c| parse_waypoint(&c).unwrap())
        .collect();
    // starting point at red
    waypoints.insert(0, Waypoint::Red);
    let mut total_distance = 0;
    for i in 0..waypoints.len() - 1 {
        print!("from: {:?} to: {:?} ", waypoints[i], waypoints[i + 1]);
        let current_distance = waypoints[i].calculate_distance(&waypoints[i + 1]) as u32;
        println!("current_distance: {}", current_distance);
        total_distance += current_distance;
    }
    total_distance
}

fn get_furthest_waypoint(init_waypoint: Waypoint, program: &str) -> (u32, Waypoint, u32) {
    let mut best_waypoint_index = 0;
    let mut best_waypoint = init_waypoint;
    let mut best_distance = 0;
    for (i, c) in program.char_indices() {
        let waypoint = parse_waypoint(&c).unwrap();
        let current_distance = init_waypoint.calculate_distance(&waypoint) as u32;
        if current_distance > best_distance {
            best_distance = current_distance;
            best_waypoint = waypoint;
            best_waypoint_index = i as u32;
        }
    }
    (best_waypoint_index, best_waypoint, best_distance)
}

fn calculate_furthest_distance(program: &str) -> u32 {
    let mut waypoints: Vec<Waypoint> = program
        .chars()
        .map(|c| parse_waypoint(&c).unwrap())
        .collect();
    // starting point at red
    waypoints.insert(0, Waypoint::Red);
    let mut total_distance = 0;
    for i in 0..waypoints.len() - 1 {
        println!("position: {:?}", waypoints[i]);
        let rest_program: String = waypoints
            .clone()
            .into_iter()
            .skip(i + 1)
            .map(|w| w.to_char())
            .collect();
        match rest_program.len() {
            0 => break,
            _ => {
                let (furthest_waypoint_index, _, furthest_distance) =
                    get_furthest_waypoint(waypoints[i], &rest_program);
                println!("furthest_waypoint: {:?}", furthest_waypoint_index);
                total_distance += furthest_distance;
                waypoints.swap(i + 1, furthest_waypoint_index as usize + i + 1);
            }
        }
    }
    total_distance
}

fn main() {
    let robot_program: String = parse_input("data/input.txt");
    println!("Answer 1: {:?}", calculate_robot_distance(&robot_program));
    println!(
        "Answer 2: {:?}",
        calculate_furthest_distance(&robot_program)
    );
}

#[test]
fn test_example_parse_input() {
    let robot_program: String = parse_input("data/example.txt");
    assert_eq!(robot_program, "obbvb");
}

#[test]
fn test_example_calculate_robot_distance_1() {
    assert_eq!(calculate_robot_distance("roygbv"), 11);
}

#[test]
fn test_example_calculate_robot_distance_2() {
    assert_eq!(calculate_robot_distance("vbgyor"), 30);
}

#[test]
fn test_example_calculate_robot_distance_3() {
    assert_eq!(calculate_robot_distance("vvvvvv"), 35);
}

#[test]
fn test_full_example_calculate_robot_distance() {
    let robot_program: String = parse_input("data/example.txt");
    assert_eq!(calculate_robot_distance(&robot_program), 16);
}
