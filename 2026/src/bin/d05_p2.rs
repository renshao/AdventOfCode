use std::collections::HashSet;
use std::io;

#[derive(Debug)]
enum Button {
    Append { n: char },
    Multiply { n: u32 },
    Divide { n: u32 },
    Replace { a: char, b: char },
    Octal,
    Backspace
}

impl Button {
    fn pressed(&self, current_val: u32) -> u32 {
        match self {
            Button::Append { n } => format!("{current_val}{n}").parse::<u32>().unwrap(),
            Button::Multiply { n } => current_val * n,
            Button::Divide { n } => current_val / n,
            Button::Replace { a, b } => format!("{}", current_val).replace(*a, &b.to_string()).parse::<u32>().unwrap(),
            Button::Octal => format!("{:o}", current_val).parse::<u32>().unwrap(),
            Button::Backspace => current_val / 10
        }
    }

    fn new(text: &str) -> Button {
        if text.chars().nth(0).unwrap() == '*' {
            Button::Multiply { n: text.chars().nth(1).unwrap().to_digit(10).unwrap() }
        } else if text.chars().nth(0).unwrap() == '/' {
            Button::Divide { n: text.chars().nth(1).unwrap().to_digit(10).unwrap() }
        } else if text == "oct" {
            Button::Octal
        } else if text == "bksp" {
            Button::Backspace
        } else if text.contains("->") {
            let chars: Vec<char> = text.chars().collect();
            Button::Replace { a: chars[0], b: chars[3] }
        } else {
            Button::Append { n: text.parse::<char>().unwrap() }
        }
    }
}

fn dfs(root: u32, visited: &mut HashSet<u32>, buttons: &Vec<Button>) {
    if visited.contains(&root) {
       return;
    }
    visited.insert(root);

    // Check if we are able to reach i from root
    for button in buttons {
        let next_val = button.pressed(root);
        if next_val > 9999 {
            continue;
        }
        if !visited.contains(&next_val) {
            dfs(next_val, visited, buttons);
        }
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input = input.trim_end().to_string();

    let buttons: Vec<Button> = input
        .split(' ')
        .map(|b| &b[1..b.len() - 1])
        .map(|b| Button::new(b))
        .collect();

    let mut visited: HashSet<u32> = HashSet::new();

    // DFS
    dfs(0, &mut visited, &buttons);
    println!("{}", visited.iter().sum::<u32>());
}