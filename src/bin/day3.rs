fn biggest_combination(digit_list: Vec<i32>) -> i32 {
    let (index, first_digit) = digit_list
        .iter()
        .take(digit_list.len() - 1)
        .enumerate()
        .max_by(|(index_1, digit_1), (index_2, digit_2)| (digit_1, -(*index_1 as i32)).cmp(&(digit_2, -(*index_2 as i32))))
        .unwrap();

    let second_digit = digit_list
        .iter()
        .skip(index + 1)
        .max()
        .unwrap();

    return 10*first_digit + second_digit;
}

fn main() {
    let result = std::io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .take_while(|line| line.is_empty() == false)
        .map(|line| line.chars().map(|c| c.to_digit(10).unwrap() as i32).collect::<Vec<i32>>())
        .map(biggest_combination)
        .inspect(|x| println!("{}", x))
        .sum::<i32>();

    println!("Result: {}", result);
}
