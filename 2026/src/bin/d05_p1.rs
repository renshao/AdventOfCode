use std::collections::HashSet;
use std::io;

fn apply_button(current_val: u32, op: &str) -> u32 {
    if op.chars().nth(0).unwrap() == '*' {
        current_val * op[1..op.len()].parse::<u32>().unwrap()
    } else if op.chars().nth(0).unwrap() == '/' {
        current_val / op[1..op.len()].parse::<u32>().unwrap()
    } else if op == "oct" {
        format!("{:o}", current_val).parse::<u32>().unwrap()
    } else if op == "bksp" {
        current_val / 10
    } else if op.contains("->") {
        format!("{}", current_val).replace(op.chars().nth(0).unwrap(), &op.chars().nth(3).unwrap().to_string()).parse::<u32>().unwrap()
    } else {
        format!("{current_val}{op}").parse::<u32>().unwrap()
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input = input.trim_end().to_string();

    let buttons: Vec<&str> = input.split(' ').map(|b| &b[1..b.len() - 1]).collect();
    println!("{:?}", buttons);
    let count = buttons.len();

    let mut unique_nums: HashSet<u32> = HashSet::new();
    unique_nums.insert(0);

    for i in 0..count {
        let op1 = buttons[i];
        let mut value1 = apply_button(0, op1);
        if value1 == 0 { continue; }
        unique_nums.insert(value1);

        for j in 0..count {
            let op2 = buttons[j];
            let value2 = apply_button(value1, op2);
            if value2 == 0 { continue; }
            unique_nums.insert(value2);

            for k in 0..count {
                let op3 = buttons[k];
                let value3 = apply_button(value2, op3);
                if value3 == 0 { continue; }
                unique_nums.insert(value3);
            }
        }
    }

    println!("{}", unique_nums.iter().sum::<u32>());
}