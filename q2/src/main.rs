use std::fs;

fn has_repeating_pattern(n: u64) -> bool {
    let s = n.to_string();
    let len = s.len();

    if s.len() < 2 || s.len() % 2 != 0 {
        return false;
    }

    let half = len / 2;
    let first = &s[..half];
    let second = &s[half..];

    if first.starts_with('0') {
        return false;
    }

    first == second
}

fn main() -> std::io::Result<()> {
    let mut sum: u64 = 0;
    let contents = fs::read_to_string("input.txt")?;

    for range in contents.split(',') {
        let range = range.trim();

        let (start, end) = range
        .split_once('-')
        .expect("Invalid range format");

        let start: u64 = start.parse().expect("Invalid start number");
        let end: u64 = end.parse().expect("Invalid end number");

        for n in start..=end {
            if has_repeating_pattern(n) {
                sum += n;
            }
        }
    }

    println!("SUM: {}", sum);
    Ok(())
}
