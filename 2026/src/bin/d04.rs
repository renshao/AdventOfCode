use std::collections::HashSet;
use std::io;
use std::io::Write;

fn compute_min(barcode: &[u8]) -> usize {
    let barcode_len = barcode.len();
    // try each print_length, starting from 1, end with barcode_len
    for l in 1..=barcode_len {
        print!("\rwindow size: {} of {}", l, barcode_len);
        std::io::stdout().flush().unwrap();
        let mut position_char_set : Vec<HashSet<u8>> = vec![HashSet::new(); l];

        // for each window
        for w in (0..barcode.len()).step_by(l) {
            for i in 0..l {
                let index = w + i;
                if index >= barcode_len {
                   break;
                }
                position_char_set[i].insert(barcode[index]);
            }
        }

        let mut suitable = true;
        for char_set in &position_char_set {
            let current_suitable = char_set.len() == 1 || (char_set.len() == 2 && char_set.contains(&b'?'));
            if !current_suitable {
                suitable = false;
                break;
            }
        }
        if suitable {
            return l;
        }
    }

    barcode_len
}

fn main() {
    let mut total = 0;
    let mut concat_line = String::new();
    for line in io::stdin().lines() {
        let line = line.unwrap();
        total += compute_min(line.as_bytes());
        concat_line.push_str(&line);
    }
    println!();
    println!("Part 1: {}", total);
    println!();
    let part2_result = compute_min(concat_line.as_bytes());
    println!("Part 2: {}", part2_result);
}