use std::collections::HashMap;

fn parse_input(file: &str) -> Vec<String> {
    let contents = std::fs::read_to_string(file).unwrap();
    let lines: Vec<&str> = contents.lines().collect();
    //just one line
    lines
        .first()
        .map(|s| s.to_string())
        .unwrap()
        .split_ascii_whitespace()
        .map(|s| s.to_string().replace("[", "").replace("]", ""))
        .collect()
}

fn press_oct(mut n: u64) -> u64 {
    let mut result = 0;
    let mut place = 1;

    while n > 0 {
        let remainder = n % 8;
        result += remainder * place;
        place *= 10;
        n /= 8;
    }

    result
}

fn press_button(button: &str, value: u64) -> u64 {
    if button.contains("*") {
        value * button.replace("*", "").parse::<u64>().unwrap()
    } else if button.contains("/") {
        value / button.replace("/", "").parse::<u64>().unwrap()
    } else if button.contains("->") {
        let (button_value_a, button_value_b) = button.split_once("->").unwrap();
        value
            .to_string()
            .replace(button_value_a, button_value_b)
            .parse::<u64>()
            .unwrap()
    } else if button == "oct" {
        press_oct(value)
    } else if button == "bksp" {
        let val = value.to_string();
        if val.len() == 1 {
            0
        } else {
            val[..val.len() - 1].parse::<u64>().unwrap()
        }
    } else {
        // [A]
        if value == 0 {
            button.parse::<u64>().unwrap()
        } else {
            let val = value.to_string() + button;
            val.parse::<u64>().unwrap()
        }
    }
}

fn render_buttons(buttons_available: &Vec<&str>) -> String {
    let mut result = String::new();
    for button in buttons_available {
        result.push_str(&format!("[{}] ", button));
    }
    result
}

fn get_numbers_possible_from_buttons(buttons_available: &[String]) -> HashMap<u64, Vec<&str>> {
    let mut buttons_map: HashMap<u64, Vec<&str>> = HashMap::new();
    println!("0: (no buttons pushed)");
    buttons_map.insert(0, vec![]);
    let mut current_layer = vec![0];
    for _ in 0..3 {
        let mut next_layer = Vec::new();
        println!("\nCurrent layer: {:?}", current_layer);

        for value in &current_layer {
            for button in buttons_available {
                let next_value = press_button(button, *value);
                println!("Next value: {}", next_value);
                if buttons_map.contains_key(&next_value) {
                    continue;
                }
                let mut next_presses = buttons_map[value].clone();
                next_presses.push(button.as_str());
                println!("{}: {}", next_value, render_buttons(&next_presses));
                buttons_map.insert(next_value, next_presses);
                next_layer.push(next_value);
            }
        }
        println!("Next layer: {:?}", next_layer);

        current_layer = next_layer;
    }

    buttons_map
}

fn get_numbers_possible_digits_limited(buttons_available: &[String]) -> HashMap<u64, Vec<&str>> {
    let mut buttons_map: HashMap<u64, Vec<&str>> = HashMap::new();
    println!("0: (no buttons pushed)");
    buttons_map.insert(0, vec![]);
    let mut current_layer = vec![0];
    let mut is_there_next_layer = true;
    // update interation, ilimited presses
    while is_there_next_layer {
        let mut next_layer = Vec::new();
        println!("\nCurrent layer: {:?}", current_layer);

        for value in &current_layer {
            for button in buttons_available {
                let next_value = press_button(button, *value);
                println!("Next value: {}", next_value);
                if next_value.to_string().len() > 4 {
                    // limit to 4 digits
                    continue;
                }
                if buttons_map.contains_key(&next_value) {
                    continue;
                }
                let mut next_presses = buttons_map[value].clone();
                next_presses.push(button.as_str());
                println!("{}: {}", next_value, render_buttons(&next_presses));
                buttons_map.insert(next_value, next_presses);
                next_layer.push(next_value);
            }
        }
        println!("Next layer: {:?}", next_layer);
        if next_layer.is_empty() {
            is_there_next_layer = false;
        }
        current_layer = next_layer;
    }

    buttons_map
}

fn sum_every_reacheable_number_three_presses(buttons_available: &[String]) -> u64 {
    get_numbers_possible_from_buttons(buttons_available)
        .keys()
        .sum()
}

fn sum_every_reacheable_number_four_digits(buttons_available: &[String]) -> u64 {
    get_numbers_possible_digits_limited(buttons_available)
        .keys()
        .sum()
}

fn main() {
    let buttons: Vec<String> = parse_input("data/input.txt");
    println!(
        "Answer 1: {:?}",
        sum_every_reacheable_number_three_presses(&buttons)
    );
    println!(
        "Answer 2: {:?}",
        sum_every_reacheable_number_four_digits(&buttons)
    );
}

#[test]
fn test_example_parse_input() {
    let buttons: Vec<String> = parse_input("data/example.txt");
    assert_eq!(buttons[0], "9");
    assert_eq!(buttons[1], "*9");
    assert_eq!(buttons[2], "/2");
    assert_eq!(buttons[3], "1->9");
    assert_eq!(buttons[4], "oct");
    assert_eq!(buttons[5], "bksp");
}

#[test]
fn test_example_get_numbers_possible_from_buttons() {
    let buttons: Vec<String> = parse_input("data/example.txt");
    let buttons_map = get_numbers_possible_from_buttons(&buttons);
    let buttons_map_expected: HashMap<u64, Vec<&str>> = HashMap::from([
        (0, vec![]),
        (1, vec!["9", "oct", "bksp"]),
        (2, vec!["9", "/2", "/2"]),
        (4, vec!["9", "/2"]),
        (5, vec!["9", "oct", "/2"]),
        (8, vec!["9", "*9", "bksp"]),
        (9, vec!["9"]),
        (11, vec!["9", "oct"]),
        (13, vec!["9", "oct", "oct"]),
        (36, vec!["9", "/2", "*9"]),
        (40, vec!["9", "*9", "/2"]),
        (49, vec!["9", "9", "/2"]),
        (81, vec!["9", "*9"]),
        (89, vec!["9", "*9", "1->9"]),
        (99, vec!["9", "9"]),
        (119, vec!["9", "oct", "9"]),
        (121, vec!["9", "*9", "oct"]),
        (143, vec!["9", "9", "oct"]),
        (729, vec!["9", "*9", "*9"]),
        (819, vec!["9", "*9", "9"]),
        (891, vec!["9", "9", "*9"]),
        (999, vec!["9", "9", "9"]),
    ]);
    assert_eq!(buttons_map, buttons_map_expected);
}

#[test]
fn test_example_sum_every_reacheable_number_three_presses() {
    let buttons: Vec<String> = parse_input("data/example.txt");
    assert_eq!(sum_every_reacheable_number_three_presses(&buttons), 4268);
}

#[test]
fn test_press_oct() {
    assert_eq!(press_oct(123), 173);
    assert_eq!(press_oct(173), 255);
}

#[test]
fn test_press_button() {
    assert_eq!(press_button("3", 0), 3);
    assert_eq!(press_button("3", 3), 33);

    assert_eq!(press_button("*11", 0), 0);
    assert_eq!(press_button("*11", 123), 1353);

    assert_eq!(press_button("/7", 118), 16);
    assert_eq!(press_button("/7", 16), 2);

    assert_eq!(press_button("1->8", 101), 808);
    assert_eq!(press_button("0->8", 0), 8);

    assert_eq!(press_button("oct", 123), 173);
    assert_eq!(press_button("oct", 173), 255);

    assert_eq!(press_button("bksp", 26), 2);
    assert_eq!(press_button("bksp", 2), 0);
    assert_eq!(press_button("bksp", 0), 0);
}

#[test]
fn test_example_sum_every_reacheable_number_four_digits() {
    let buttons: Vec<String> = parse_input("data/example.txt");
    assert_eq!(sum_every_reacheable_number_four_digits(&buttons), 35332647);
}
