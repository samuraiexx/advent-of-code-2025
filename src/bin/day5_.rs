fn main() {
    let mut fresh_ranges = std::io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .take_while(|line| line.is_empty() == false)
        .map(|line| {
            let mut elements = line.split('-').map(|s| s.parse::<u64>().unwrap());

            (elements.next().unwrap(), elements.next().unwrap())
        })
        .collect::<Vec<(u64, u64)>>();

    fresh_ranges.sort();

    let result = fresh_ranges
        .iter()
        .fold(Vec::new(), |mut acc, x| {
            if acc.is_empty() {
                acc.push(*x);
            } else {
                let last = acc.last_mut().unwrap();

                if x.0 <= last.1 + 1 {
                    last.1 = last.1.max(x.1);
                } else {
                    acc.push(*x);
                }
            }

            acc
        })
        .iter()
        .map(|(start, end)| end - start + 1)
        .sum::<u64>();

    println!("Result: {}", result);
}
