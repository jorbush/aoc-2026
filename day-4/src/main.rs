fn parse_input(file: &str) -> Vec<String> {
    let contents = std::fs::read_to_string(file).unwrap();
    contents.lines().map(String::from).collect()
}

fn display_barcodes(barcodes: &[String]) {
    for barcode in barcodes {
        println!("{}", barcode);
    }
}

fn is_valid_sequence(sequence: &str, barcode: &str) -> bool {
    let produce_seq = sequence.repeat(barcode.len() / sequence.len() + 1);
    // println!(
    //     "produce_seq: {}, is_valid: {}",
    //     produce_seq,
    //     produce_seq == barcode
    // );
    for (i, c) in barcode.chars().enumerate() {
        if c == '?' {
            continue;
        }
        if c != produce_seq.as_bytes()[i] as char {
            return false;
        }
    }
    true
}

fn build_buttons(k: usize, barcode: &str) -> String {
    let mut buttons = vec!['?'; k];
    let mut button_idx = 0;

    for c in barcode.chars() {
        // println!("buttons: {:?}", buttons);
        // println!(
        //     "k: {}, button_idx: {}, buttons[button_idx]: {}, c: {}",
        //     k, button_idx, buttons[button_idx], c
        // );
        if c != '?' && buttons[button_idx] == '?' {
            buttons[button_idx] = c;
        }
        button_idx += 1;
        if button_idx == k {
            button_idx = 0;
        }
    }

    for b in &mut buttons {
        if *b == '?' {
            *b = 'r';
        }
    }

    buttons.into_iter().collect()
}

fn get_shortest_sequence(barcode: &str) -> String {
    for k in 1..barcode.len() {
        let current_seq = build_buttons(k, barcode);
        println!("k: {}, current_seq: {}", k, current_seq);
        if is_valid_sequence(&current_seq, barcode) {
            return current_seq;
        }
    }
    barcode.to_string()
}

fn calculate_total_number_instructions(barcodes: &Vec<String>) -> u32 {
    let mut result = 0;
    for barcode in barcodes {
        println!(
            "\ncalculating shortest seq instructions num for: {}",
            barcode
        );
        let short_seq = get_shortest_sequence(barcode.as_str());
        println!("cost shortest seq: {}\n", short_seq.len());
        result += short_seq.len() as u32;
    }
    result
}

fn convert_giant_barcode(barcodes: &Vec<String>) -> String {
    barcodes.join("")
}

fn main() {
    let barcodes: Vec<String> = parse_input("data/input.txt");
    display_barcodes(&barcodes);
    println!(
        "Answer 1: {:?}",
        calculate_total_number_instructions(&barcodes)
    );
    let giant_barcode = convert_giant_barcode(&barcodes);
    println!(
        "Answer 2: {:?}",
        calculate_total_number_instructions(&vec![giant_barcode])
    );
}

#[test]
fn test_example_parse_input() {
    let barcodes: Vec<String> = parse_input("data/example.txt");
    // rgbrgbrgbr
    // ?rv
    // o??v???y
    // ??bg?v??
    // ??b?????
    // ???
    assert_eq!(barcodes[0], "rgbrgbrgbr");
    assert_eq!(barcodes[1], "?rv");
    assert_eq!(barcodes[2], "o??v???y");
    assert_eq!(barcodes[3], "??bg?v??");
    assert_eq!(barcodes[4], "??b?????");
}

#[test]
fn test_get_shortest_sequence() {
    assert_eq!(get_shortest_sequence("rgbrgbrgbr"), "rgb");
}

#[test]
fn test_get_shortest_sequence_illegible_color() {
    assert_eq!(get_shortest_sequence("?rv"), "vr");
}

#[test]
fn test_calculate_num_instruction_example_1() {
    assert_eq!(get_shortest_sequence("rgbrgbrgbr").len(), 3);
}

#[test]
fn test_calculate_num_instruction_example_2() {
    assert_eq!(get_shortest_sequence("?rv").len(), 2);
}

#[test]
fn test_calculate_num_instruction_example_3() {
    assert_eq!(get_shortest_sequence("o??v???y").len(), 5);
}

#[test]
fn test_calculate_num_instruction_example_4() {
    assert_eq!(get_shortest_sequence("??bg?v??").len(), 4);
}

#[test]
fn test_calculate_num_instruction_example_5() {
    assert_eq!(get_shortest_sequence("??b?????").len(), 1);
}

#[test]
fn test_calculate_total_num_instruction_example() {
    let barcodes: Vec<String> = parse_input("data/example.txt");
    assert_eq!(calculate_total_number_instructions(&barcodes), 16);
}

#[test]
fn test_collect_as_giant_barcode() {
    let barcodes: Vec<String> = parse_input("data/example_2.txt");
    assert_eq!(
        convert_giant_barcode(&barcodes),
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
    );
}

#[test]
fn test_calculate_total_num_instruction_giant_barcode() {
    let barcodes: Vec<String> = parse_input("data/example_2.txt");
    let giant_barcode = convert_giant_barcode(&barcodes);
    assert_eq!(
        calculate_total_number_instructions(&vec![giant_barcode]),
        16
    );
}
