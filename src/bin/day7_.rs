use std::collections::HashMap;

fn backtracking(
    lines: &Vec<Vec<char>>,
    memo: &mut HashMap<(usize, usize), u64>,
    beam_row: usize,
    beam_column: usize,
) -> u64 {
    if memo.contains_key(&(beam_row, beam_column)) {
        return *memo.get(&(beam_row, beam_column)).unwrap();
    }

    if beam_row == lines.len() - 1 {
        return 1;
    }

    if lines[beam_row + 1][beam_column] == '^' {
        let left_result = backtracking(lines, memo, beam_row + 1, beam_column + 1);
        let right_result = backtracking(lines, memo, beam_row + 1, beam_column - 1);

        memo.insert((beam_row, beam_column), left_result + right_result);
    } else {
        let result = backtracking(lines, memo, beam_row + 1, beam_column);

        memo.insert(
            (beam_row, beam_column),
            result,
        );
    }

    return *memo.get(&(beam_row, beam_column)).unwrap();
}

fn main() {
    let mut lines = std::io::stdin()
        .lines()
        .map(|line| line.unwrap().chars().collect::<Vec<char>>());

    let first_line = lines.next().unwrap();
    let lines = lines.collect::<Vec<Vec<char>>>();
    let mut memo: HashMap<(usize, usize), u64> = HashMap::new();

    let result = backtracking(
        &lines,
        &mut memo,
        0,
        first_line.iter().position(|c| *c == 'S').unwrap(),
    );

    println!("Result: {}", result);
}
