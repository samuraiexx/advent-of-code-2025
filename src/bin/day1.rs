const MOD: i32 = 100;

fn main() {
    // take lines until empty line

    let result = std::io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .take_while(|line| !line.is_empty())
        .map(|line| 
            line[1..].parse::<i32>().unwrap() * match line.chars().nth(0).unwrap() {
                'R' => 1,
                'L' => -1,
                _ => 0,
        })
        .inspect(|x| println!("{}", x))
        .fold((50, 0), |mut acc, x|{
            acc.0 = (acc.0 + x)%MOD;

            if acc.0 == 0 {
                acc.1 += 1;
            }

            return acc;
        });

    println!("Result: {}, {}", result.0, result.1);
}