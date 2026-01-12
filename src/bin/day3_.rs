fn biggest_combination(digit_list: Vec<i64>) -> i64 {
    return (0..12).rev().fold(
        (0, 0, 10_i64.pow(11)),
        |(number, skip_size, power), digit_position| {
            let (index, digit) = digit_list
                .iter()
                .take(digit_list.len() - digit_position)
                .skip(skip_size)
                .enumerate()
                .max_by(|(index_1, digit_1), (index_2, digit_2)| {
                    (digit_1, -(*index_1 as i64)).cmp(&(digit_2, -(*index_2 as i64)))
                })
                .unwrap();

            return (
                number + digit * (power as i64),
                skip_size + index + 1,
                power / 10,
            );
        },
    ).0;
}

fn main() {
    let result = std::io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .take_while(|line| line.is_empty() == false)
        .map(|line| {
            line.chars()
                .map(|c| c.to_digit(10).unwrap() as i64)
                .collect::<Vec<i64>>()
        })
        .map(biggest_combination)
        .inspect(|x| println!("{}", x))
        .sum::<i64>();

    println!("Result: {}", result);
}
