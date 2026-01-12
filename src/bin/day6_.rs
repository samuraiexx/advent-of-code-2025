enum Operation {
    Plus,
    Multiply,
}

fn main() {
    let lines = std::io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .take_while(|line| line.is_empty() == false)
        .collect::<Vec<String>>();

    let number_lines = lines
        .iter()
        .take(lines.len() - 1)
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();

    let operations = lines
        .last()
        .unwrap()
        .chars()
        .enumerate()
        .filter(|(_, c)| *c != ' ')
        .map(|(i, c)| match c {
            '+' => (i, Operation::Plus),
            '*' => (i, Operation::Multiply),
            _ => unreachable!(),
        })
        .collect::<Vec<(usize, Operation)>>();

    let result = operations
        .iter()
        .rev()
        .fold(
            (lines.first().unwrap().len(), Vec::<u64>::new()),
            |(last_index, mut acc), (index, op)| {
                let numbers = (*index..last_index).map(|column| {
                    number_lines.iter().fold(0, |acc, line| {
                        match line[column].to_digit(10) {
                            Some(d) => acc*10_u64 + d as u64,
                            None => acc,
                        }
                    })
                });


                let result = numbers
                .fold(
                    match op {
                        Operation::Plus => 0,
                        Operation::Multiply => 1,
                    },
                    |acc, n| match op {
                        Operation::Plus => acc + n,
                        Operation::Multiply => acc * n,
                    },
                );

                acc.push(result);
                (if *index > 0 {*index - 1} else {0}, acc)
            },
        )
        .1
        .iter()
        .sum::<u64>();

    println!("Result: {}", result);
}
