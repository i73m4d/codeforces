use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let n: usize = iter.next().unwrap().parse().unwrap();
    let k: usize = iter.next().unwrap().parse().unwrap();

    let mut threshold = 0;
    let mut count = 0;

    for i in 0..n {
        let score: usize = iter.next().unwrap().parse().unwrap();

        if i == k - 1 {
            threshold = score;
        }

        if score > 0 && (i < k || score == threshold) {
            count += 1;
        }
    }

    println!("{count}");
}
