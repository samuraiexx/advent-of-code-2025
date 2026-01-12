const MOD: i32 = 100;

fn main() {
    let result = std::io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .take_while(|line| !line.is_empty())
        .map(|line| {
            line[1..].parse::<i32>().unwrap()
                * match line.chars().nth(0).unwrap() {
                    'R' => 1,
                    'L' => -1,
                    _ => 0,
                }
        })
        .fold((50, 0), |(position, count), rotation| {
            let new_position = position + rotation % MOD;
            let extra_count =
                if new_position == 0 || new_position >= MOD || position > 0 && new_position < 0 {
                    1
                } else {
                    0
                };

            (
                (new_position % MOD + MOD) % MOD,
                count + rotation.abs() / MOD + extra_count,
            )
        });

    println!("Result: {}, {}", result.0, result.1);
}
