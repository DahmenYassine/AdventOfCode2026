use std::fs;
use std::collections::HashMap;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string("./src/bin/Day1Input.txt")?;
    let mut ids = HashMap::new();
    for line in content.lines() {
        if !ids.contains_key(&line.to_string()) {
            ids.insert(line.to_string(), 1);
        }
        else{
            ids.insert(line.to_string(), ids.get(&line.to_string()).unwrap() + 1);
        }
    }
    let mut entries: Vec<_> = ids.into_iter().collect();
    entries.sort_by(|a, b| a.1.cmp(&b.1));

    let least_3_keys: Vec<_> = entries
        .into_iter()
        .take(3)
        .map(|(key, _)| key)
        .collect();
    let mut mul=1;
    for v in least_3_keys {
        mul=mul*(v.parse::<i32>().unwrap());
    }
    println!("Final result:{}", mul);
    Ok(())
}
