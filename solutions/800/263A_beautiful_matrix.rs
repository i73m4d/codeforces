use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let mut position = (0usize, 0usize);

    for i in 0..5 {
        for j in 0..5 {
            let value: usize = iter.next().unwrap().parse().unwrap();

            if value == 1 {
                position = (i, j);
            }
        }
    }

    let moves = position.0.abs_diff(2) + position.1.abs_diff(2);

    println!("{}", moves);
}
