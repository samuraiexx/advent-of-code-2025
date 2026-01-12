fn main() {
    let result = std::io::stdin()
        .lines()
        .map(|line| line.unwrap().chars().collect::<Vec<char>>())
        .fold::<(Vec<char>, u64), _>((Vec::new(), 0), |(mut state, count), line| {
            if state.is_empty() {
                let new_state = line
                    .iter()
                    .map(|c| if *c == 'S' { '|' } else { *c })
                    .collect::<Vec<char>>();
                return (new_state, count);
            }

            let new_count = line
                .iter()
                .enumerate()
                .map(|(index, line_char)| {
                    let state_char = state[index];

                    match (state_char, line_char) {
                        ('|', '^') => {
                            state[index] = '.';

                            if index < state.len() - 1 {
                                state[index + 1] = '|';
                            }

                            if index > 0 {
                                state[index - 1] = '|';
                            }
                            1
                        }
                        _ => 0,
                    }
                })
                .sum::<u64>()
                + count;

            (state, new_count)
        }).1;

        println!("Result: {}", result);
}
