use std::io;

fn square_coords(i: usize, j: usize, size: usize) -> Vec<Vec<(usize, usize)>> {
    vec![vec![(i, j), (i + size - 1, j), (i + size - 1, j + size -1), (i, j + size - 1)]]
}

fn compute_rotate_coords(i: usize, j: usize, size: usize) -> Vec<Vec<(usize, usize)>> {
    let mut coords: Vec<Vec<(usize, usize)>> = Vec::new();
    for r in 0..size - 1 {
        coords.push(vec![
            (i + r, j),
            (i + size - 1, j + r),
            (i + size - 1 - r, j + size -1),
            (i, j + size - 1 - r)]);
    }
    coords
}

fn scan(size: usize, map: &Vec<Vec<char>>, is_rotate: bool) -> usize {
    let mut count: usize = 0;
    let n = map.len() - size + 1;
    for i in 0..n {
        for j in 0..n {
            let coords = if is_rotate { compute_rotate_coords(i, j, size) } else { square_coords(i, j, size) };
            for c in coords {
                let mut is_tree = true;
                for (row, col) in c {
                    if map[row][col] != '#' {
                        is_tree = false;
                        break;
                    }
                }
                if is_tree {
                    count += 1;
                }
            }
        }
    }

    count
}

fn main() {
    let mut map: Vec<Vec<char>> = Vec::new();
    for line in io::stdin().lines() {
        map.push(line.unwrap().chars().collect());
    }

    let map_size = map.len();
    let mut total = 0;
    for size in 2..=map_size {
        total += scan(size, &map, false);
    }
    println!("Part 1: {}", total);

    total = 0;
    for size in 2..=map_size {
        total += scan(size, &map, true);
    }
    println!("Part 2: {}", total);
}
