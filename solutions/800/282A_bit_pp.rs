use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let n: usize = iter.next().unwrap().parse().unwrap();

    let mut x = 0;

    for _ in 0..n {
        let operation = iter.next().unwrap();

        match operation {
            "++X" | "X++" => x += 1,
            "--X" | "X--" => x -= 1,
            _ => panic!("Invalid operation"),
        }
    }

    println!("{x}");
}
