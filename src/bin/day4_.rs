fn main() {
    static DX: [i32; 8] = [1, 1, 1, -1, -1, -1, 0, 0];
    static DY: [i32; 8] = [0, 1, -1, 0, 1, -1, 1, -1];

    let mut matrix = std::io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();

    let rows = matrix.len();
    let columns = matrix[0].len();

    let mut has_changes = true;
    let mut global_count = 0;

    while has_changes {
        has_changes = false;

        for i in 0..rows {
            for j in 0..columns {
                let mut count = 0;

                if matrix[i][j] != '@' {
                    continue;
                }

                for (dx, dy) in DX.iter().zip(DY.iter()) {
                    let x = i as i32 + *dx;
                    let y = j as i32 + *dy;

                    if x >= 0 && x < (rows as i32) && y >= 0 && y < (columns as i32) && matrix[x as usize][y as usize] == '@' {
                        count += 1;
                    }
                }

                if count < 4 {
                    matrix[i][j] = '.';
                    global_count += 1;
                    has_changes = true;
                }
            }
        }
    }

    println!("Result: {}", global_count);
}
