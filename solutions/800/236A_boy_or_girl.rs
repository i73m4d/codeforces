use std::{
    collections::HashSet,
    io::{self},
};

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let set: HashSet<char> = input.trim().chars().collect();

    if set.len() % 2 == 0 {
        println!("CHAT WITH HER!");
    } else {
        println!("IGNORE HIM!");
    }
}
