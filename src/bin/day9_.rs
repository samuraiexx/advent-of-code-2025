fn main() {
    let coordinates = std::io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .map(|line| {
            let mut coordinates = line.split(',').map(|s| s.parse::<u64>().unwrap());

            (coordinates.next().unwrap(), coordinates.next().unwrap())
        })
        .collect::<Vec<(u64, u64)>>();

    let mut verticals = coordinates
        .iter()
        .zip(coordinates.iter().cycle().skip(1))
        .filter(|((x1, _), (x2, _))| x1 == x2)
        .map(|((x1, y1), (_, y2))| (*x1, *y1.min(y2), *y1.max(y2)))
        .collect::<Vec<_>>();

    verticals.sort();

    let mut horizontals = coordinates
        .iter()
        .zip(coordinates.iter().cycle().skip(1))
        .filter(|((_, y1), (_, y2))| y1 == y2)
        .map(|((x1, y1), (x2, _))| (*y1, *x1.min(x2), *x1.max(x2)))
        .collect::<Vec<_>>();

    horizontals.sort();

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
        .filter(|((x1, y1), (x2, y2))| {
            let x_min = *x1.min(x2);
            let x_max = *x1.max(x2);
            let y_min = *y1.min(y2);
            let y_max = *y1.max(y2);

            let start_verticals = verticals
                .binary_search(&(x_min, u64::MAX, u64::MAX))
                .unwrap_or_else(|idx| idx);
            let start_horizontals = horizontals
                .binary_search(&(y_min, u64::MAX, u64::MAX))
                .unwrap_or_else(|idx| idx);
            let end_verticals = verticals
                .binary_search(&(x_max, 0, 0))
                .unwrap_or_else(|idx| idx);
            let end_horizontals = horizontals
                .binary_search(&(y_max, 0, 0))
                .unwrap_or_else(|idx| idx);

            let vertical_blocked = verticals
                .iter()
                .take(end_verticals)
                .skip(start_verticals)
                .any(|(_, vertical_min_y, vertical_max_y)| {
                    !(vertical_min_y > &y_max || vertical_max_y < &y_min)
                });

            let horizontal_blocked = horizontals
                .iter()
                .take(end_horizontals)
                .skip(start_horizontals)
                .any(|(_, vertical_min_x, vertical_max_x)| {
                    !(vertical_min_x > &x_max || vertical_max_x < &x_min)
                });

            vertical_blocked == false && horizontal_blocked == false
        })
        .map(|((x1, y1), (x2, y2))| (x1.abs_diff(x2) + 1) * (y1.abs_diff(y2) + 1))
        .max()
        .unwrap();

    println!("Result: {:?}", result);
}
