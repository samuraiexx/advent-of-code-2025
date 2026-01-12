enum Operation {
    Plus,
    Multiply,
}

fn create_acc_vector(operations: &Vec<Operation>) -> Vec<u64> {
    let mut acc = Vec::<u64>::new();

    for op in operations {
        match op {
            Operation::Plus => acc.push(0),
            Operation::Multiply => acc.push(1),
        }
    }

    acc
}

fn main() {
    let lines = std::io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .take_while(|line| line.is_empty() == false)
        .collect::<Vec<String>>();

    let operations = lines
        .last()
        .unwrap()
        .split_whitespace()
        .map(|c| match c {
            "+" => Operation::Plus,
            "*" => Operation::Multiply,
            _ => unreachable!(),
        })
        .collect::<Vec<Operation>>();

    let result = lines
        .iter()
        .take(lines.len() - 1)
        .map(|line| {
            line
                .split_whitespace()
                .map(|s| s.parse::<u64>().unwrap())
                .collect::<Vec<u64>>()
        })
        .fold(create_acc_vector(&operations), |acc, numbers| {
            operations
                .iter()
                .enumerate()
                .map(|(i, op)| match op {
                    Operation::Plus => acc[i] + numbers[i],
                    Operation::Multiply => acc[i] * numbers[i],
                })
                .collect::<Vec<u64>>()
        })
        .iter()
        .sum::<u64>();

    println!("Result: {}", result);
}
