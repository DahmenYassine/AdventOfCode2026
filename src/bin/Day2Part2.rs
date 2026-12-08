use std::fs;
fn steps(program: &str) -> i32 {
    let mut total = 0;
    let mut prog = String::from("roygbvroygbv");

    for c in program.chars() {
        let mut distance = prog.find(c).unwrap();
        if distance == 0 {
            distance = 6;
        }
        total += distance as i32;

        prog = prog[distance..].to_string();
        while prog.len() < 12 {
            prog.push_str("roygbv");
        }
    }
    total
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string("./src/bin/Day2Input.txt")?;
    let content = content.trim();

    println!("Part 1: {}", steps(content));

    // Part 2: sort the colours in the order r v b g y o, then reuse part 1.
    let mut chars: Vec<char> = content.chars().collect();
    chars.sort_by_key(|c| "rvbgyo".find(*c).unwrap());
    let sorted: String = chars.into_iter().collect();

    println!("Part 2: {}", steps(&sorted));
    Ok(())
}