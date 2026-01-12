fn main() {
    let coordinates = std::io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .map(|line| {
            let mut coordinates = line.split(',').map(|s| s.parse::<u64>().unwrap());

            (coordinates.next().unwrap(), coordinates.next().unwrap())
        })
        .collect::<Vec<(u64, u64)>>();

    let result = coordinates
        .iter()
        .enumerate()
        .flat_map(|(index, (x, y))| {
            coordinates
                .iter()
                .enumerate()
                .filter(move |(other_index, _)| *other_index < index)
                .map(move |(_, (other_x, other_y))| ((*x, *y), (*other_x, *other_y)))
        })
        .map(|((x1, y1), (x2, y2))| (x1.abs_diff(x2) + 1) * (y1.abs_diff(y2) + 1))
        .max()
        .unwrap();

    println!("Result: {:?}", result);
}
