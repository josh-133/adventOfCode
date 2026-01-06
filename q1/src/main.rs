use std::fs;

fn div_ceil_neg(a: i32, b: i32) -> i32 {
    (-a + b - 1) / b
}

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

            code += (dial / 100) as i32;
        } else {
            let new_dial = dial - value;
            code += div_ceil_neg(dial - new_dial, 100); // count passes of 0 left
            dial = ((new_dial % 100) + 100) % 100;
        }

        dial = dial % 100;
        if dial == 0 {
            code += 1;
        }
    }

    println!("Code: {}", code);
    Ok(())
}
