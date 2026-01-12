fn divide(
    state: Vec<usize>,
    buttons: &Vec<Vec<usize>>,
    memo: &mut std::collections::HashMap<Vec<usize>, Option<usize>>,
) -> Option<usize> {
    assert!(state.iter().all(|&x| x % 2 == 0));

    match conquer(state.iter().map(|&x| x / 2).collect(), buttons, memo) {
        None => None,
        Some(steps) => Some(2 * steps),
    }
}

fn conquer(
    state: Vec<usize>,
    buttons: &Vec<Vec<usize>>,
    memo: &mut std::collections::HashMap<Vec<usize>, Option<usize>>,
) -> Option<usize> {
    if state.iter().all(|&x| x == 0) {
        return Some(0);
    }

    if let Some(&res) = memo.get(&state) {
        return res;
    }

    let result = (0_usize..(1_usize << buttons.len()))
        .filter_map(|bitset| {
            buttons
                .iter()
                .enumerate()
                .filter(|&(button_index, _)| (bitset & (1 << button_index)) != 0)
                .fold(Some(state.clone()), |acc, (_, button)| match acc {
                    None => None,
                    Some(acc) => acc
                        .iter()
                        .zip(button.iter())
                        .all(|(&voltage_list_entry, &button_voltage_entry)| {
                            voltage_list_entry >= button_voltage_entry
                        })
                        .then(|| {
                            acc.iter()
                                .zip(button.iter())
                                .map(|(a, b)| a - b)
                                .collect::<Vec<usize>>()
                        }),
                })
                .filter(|voltage_list| {
                    voltage_list
                        .iter()
                        .all(|&voltage_list_entry| voltage_list_entry % 2 == 0)
                })
                .and_then(|even_voltage_list| divide(even_voltage_list, buttons, memo))
                .map(|steps| steps + bitset.count_ones() as usize)
        })
        .min();

    memo.insert(state, result);
    result
}

fn main() {
    let result = std::io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .map(|line| {
            println!("{}", line);

            let size = line
                .split(' ')
                .next()
                .unwrap()
                .trim_start_matches('[')
                .trim_end_matches(']')
                .chars()
                .count();

            let buttons = line
                .split(' ')
                .skip(1)
                .take_while(|button_str| button_str.starts_with('(') && button_str.ends_with(')'))
                .map(|button_str| {
                    button_str
                        .trim_start_matches('(')
                        .trim_end_matches(')')
                        .split(',')
                        .map(|s| s.parse::<usize>().unwrap())
                        .fold(vec![0usize; size], |mut acc, pos| {
                            acc[pos] += 1;
                            acc
                        })
                })
                .collect::<Vec<Vec<usize>>>();

            let initial_state = line
                .split(' ')
                .skip(1 + buttons.len())
                .next()
                .unwrap()
                .trim_start_matches('{')
                .trim_end_matches('}')
                .split(',')
                .map(|s| s.parse::<usize>().unwrap())
                .collect::<Vec<usize>>();

            let mut memo = std::collections::HashMap::new();
            conquer(initial_state, &buttons, &mut memo).unwrap()
        })
        .sum::<usize>();

    println!("Result: {}", result);
}
