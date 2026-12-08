use std::fs;

fn main() {
    let content = fs::read_to_string("./src/bin/Day8Input.txt").unwrap();
    let ops: Vec<&str> = content.trim().split('\r').collect();
    let mut seed:String = ops[0][ops[0].find(':').unwrap() + 2..].to_string();
    let start:i32 = ops[1][ops[1].find(':').unwrap() + 2..].parse().unwrap();
    let length:i32 = ops[2][ops[2].find(':').unwrap() + 2..].parse().unwrap();
    println!("seed:{},start:{},length:{}", seed, start, length);

    let mut i=0;
    while seed.len() < (start+length) as usize {
        let old=seed.clone();
        let extended: Vec<char> = old.chars().skip(i).take(i + 1).collect();
        seed.extend(extended.into_iter().rev());
        i+=1;
        println!("i:{},seed:{}", i, seed);
    }
    let l = (start - 1) as usize;
    let r = (start - 1 + length) as usize;
    let passwd = &seed[l..r];
    println!("Password: {}", passwd);
}
