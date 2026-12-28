use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let n: usize = iter.next().unwrap().parse().unwrap();

    let mut can_solve: usize = 0;

    for _ in 0..n {
        let sum: u32 = (0..3)
            .map(|_| iter.next().unwrap().parse::<u32>().unwrap())
            .sum();

        if sum >= 2 {
            can_solve += 1;
        }
    }

    println!("{can_solve}");
}
