use std::fs;

fn main() -> std::io::Result<()> {

    let mut dial = 50;
    let mut code = 0;
    let contents = fs::read_to_string("input.txt")?;
    for line in contents.lines() {

        if line.is_empty() {
            continue
        }

        let direction = line.chars().next().unwrap();
        let value: i32 = line[1..].parse().unwrap();

        if direction == 'R' {
            dial = dial + value;
        } else {
            dial = dial - value;
        }

        dial = dial % 100;
        if dial == 0 {
            code += 1;
        }
    }

    println!("Code: {}", code);
    Ok(())
}
