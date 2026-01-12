fn breadth_first_search(target: u16, buttons: Vec<u16>) -> usize {
    let mut visited = vec![false; 1 << 16];
    let mut queue = std::collections::VecDeque::new();

    queue.push_back((0u16, 0usize));
    visited[0] = true;

    while let Some((current, steps)) = queue.pop_front() {
        if current == target {
            return steps;
        }

        for button in &buttons {
            let next = current ^ button;

            if !visited[next as usize] {
                visited[next as usize] = true;
                queue.push_back((next, steps + 1));
            }
        }
    }

    unreachable!()
}

fn main() {
    let result = std::io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .map(|line| {
            let target_state =
                line.split(' ')
                    .next()
                    .unwrap()
                    .trim_start_matches('[')
                    .trim_end_matches(']')
                    .chars()
                    .enumerate()
                    .fold(
                        0u16,
                        |acc, (i, c)| {
                            if c == '#' { acc | (1 << i) } else { acc }
                        },
                    );

            let buttons = line
                .split(' ')
                .skip(1)
                .take_while(|button_str| button_str.starts_with('(') && button_str.ends_with(')'))
                .map(|button_str| {
                    button_str
                        .trim_start_matches('(')
                        .trim_end_matches(')')
                        .split(',')
                        .map(|s| s.parse::<u16>().unwrap())
                        .fold(0u16, |acc, pos| acc | (1 << pos))
                })
                .collect::<Vec<u16>>();

            breadth_first_search(target_state, buttons)
        })
        .sum::<usize>();

    println!("Result: {}", result);
}
