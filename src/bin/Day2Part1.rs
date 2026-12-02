use std::fs;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // roygbv
    let content = fs::read_to_string("./src/bin/Day2Input.txt")?;
    let mut total=0;
    let mut prog = String::from("roygbvroygbv");
    for char in content.chars() {
        let mut distance =prog.find(char);
        if distance==None{
            println!("old prog:{}",prog);
            prog.push_str("roygbv");
            println!("new prog:{}",prog);
            distance=prog.find(char);
        }
        if distance.unwrap() == 0 {
            distance= Some(6);
        }
        total+=distance.unwrap() as i32;
        prog = (&prog[distance.unwrap()..]).parse()?;
        while prog.len()<12{
            prog.push_str("roygbv");
        }

        println!("Distance of {}:{}",char,distance.unwrap());
        println!("New line: {}",prog);
    }

    println!("Final result:{}",total);
    Ok(())
}
