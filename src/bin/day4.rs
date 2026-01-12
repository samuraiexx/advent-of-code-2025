fn main() {
    static DX: [i32; 8] = [1, 1, 1, -1, -1, -1, 0, 0];
    static DY: [i32; 8] = [0, 1, -1, 0, 1, -1, 1, -1];

    let matrix = std::io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();

    let result = matrix
        .iter()
        .enumerate()
        .map(|(x, row)| {
            row.iter()
                .enumerate()
                .map(|(y, element)| {
                    if (*element) != '@' {
                        return 0;
                    }

                    let count = DX
                        .iter()
                        .zip(DY.iter())
                        .map(|(dx, dy)| {
                            if x as i32 + *dx < 0
                                || x as i32 + *dx >= (matrix.len() as i32)
                                || y as i32 + *dy < 0
                                || y as i32 + *dy >= row.len() as i32
                            {
                                return 0;
                            }

                            (matrix[(x as i32 + dx) as usize][(y as i32 + dy) as usize] == '@')
                                as i32
                        })
                        .sum::<i32>();

                    (count < 4) as i32
                })
                .sum::<i32>()
        })
        .sum::<i32>();

    println!("Result: {}", result);
}
