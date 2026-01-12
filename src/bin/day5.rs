fn main() {
    let fresh_ranges = std::io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .take_while(|line| line.is_empty() == false)
        .map(|line| {
            let mut elements = line.split('-').map(|s| s.parse::<u64>().unwrap());

            (elements.next().unwrap(), elements.next().unwrap())
        })
        .collect::<Vec<(u64, u64)>>();

    let result = std::io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .take_while(|line| line.is_empty() == false)
        .map(|line| {
            (fresh_ranges.iter().any(|(start, end)| {
                let line_value = line.parse::<u64>().unwrap();
                return line_value >= *start && line_value <= *end;
            })) as i32
        })
        .sum::<i32>();

    println!("Result: {}", result);
}
