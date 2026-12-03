use std::fs;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string("./src/bin/Day3Input.txt")?;
    let rows = content.lines().count();
    let cols = content.lines().next().unwrap().len();
    let mut matrix: Vec<Vec<char>> = vec![vec!['.'; cols]; rows];
    for (i, line) in content.lines().enumerate() {
        for (j, ch) in line.chars().enumerate() {
            if ch == '#' {
                matrix[i][j] = '#';
            }
        }
    }
    let mut cnt=0;
    for i in 0..rows {
        for j in 0..cols {
            if matrix[i][j] == '#' {
                for l in j+1..cols{
                    if matrix[i][l] == '#' {
                        let lengh=l-j;
                        if i+lengh<=rows-1 && matrix[i+lengh][j] == '#' && matrix[i+lengh][j+lengh] == '#' {
                            cnt+=1;
                        }
                    }
                }
            }
        }
    }
    println!("Squares count:{}", cnt);
    Ok(())
}
