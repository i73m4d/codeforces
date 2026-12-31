use std::{
    cmp::Ordering,
    io::{self, Read},
};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let string_1 = iter.next().unwrap().trim().to_lowercase();
    let string_2 = iter.next().unwrap().trim().to_lowercase();

    match string_1.cmp(&string_2) {
        Ordering::Less => println!("-1"),
        Ordering::Equal => println!("0"),
        Ordering::Greater => println!("1"),
    }
}
