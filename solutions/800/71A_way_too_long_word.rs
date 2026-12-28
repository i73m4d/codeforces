use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let n: usize = iter.next().unwrap().parse().unwrap();

    for word in iter.take(n) {
        if word.len() <= 10 {
            println!("{word}");
        } else {
            println!(
                "{}{}{}",
                &word[..1],
                word.len() - 2,
                &word[word.len() - 1..]
            );
        }
    }
}
