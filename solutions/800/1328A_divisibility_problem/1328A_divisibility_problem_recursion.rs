use std::io::{self, Read};

fn min_steps_to_solve(a: i32, b: i32) -> i32 {
    if a % b == 0 {
        return 0;
    }

    return 1 + min_steps_to_solve(a + 1, b);
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let n: usize = iter.next().unwrap().parse().unwrap();

    for _ in 0..n {
        let a: i32 = iter.next().unwrap().parse().unwrap();
        let b: i32 = iter.next().unwrap().parse().unwrap();

        println!("{}", min_steps_to_solve(a, b));
    }
}
