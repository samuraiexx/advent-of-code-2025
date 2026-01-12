#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Pattern {
    matrix: [[bool; 3]; 3],
}

#[derive(Clone, Debug)]
struct PatternCollection {
    patterns: Vec<Pattern>,
}

// impl collect for PatternCollection
impl std::iter::FromIterator<Pattern> for PatternCollection {
    fn from_iter<I: IntoIterator<Item = Pattern>>(iter: I) -> Self {
        let mut patterns = Vec::new();
        for pattern in iter {
            patterns.push(pattern);
        }
        PatternCollection { patterns }
    }
}

impl Pattern {
    fn new(matrix: [[bool; 3]; 3]) -> Pattern {
        Pattern { matrix }
    }

    fn flip_horizontal(&self) -> Pattern {
        let mut new_matrix = [[false; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                new_matrix[i][j] = self.matrix[i][2 - j];
            }
        }
        Pattern { matrix: new_matrix }
    }

    fn flip_vertical(&self) -> Pattern {
        let mut new_matrix = [[false; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                new_matrix[i][j] = self.matrix[2 - i][j];
            }
        }
        Pattern { matrix: new_matrix }
    }

    fn rotate_90(&self) -> Pattern {
        let mut new_matrix = [[false; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                new_matrix[j][2 - i] = self.matrix[i][j];
            }
        }
        Pattern { matrix: new_matrix }
    }

    fn generate_group(&self) -> PatternCollection {
        let mut patterns = Vec::new();
        let mut current = self.clone();

        for _ in 0..4 {
            patterns.push(current.clone());
            patterns.push(current.clone().flip_horizontal());
            patterns.push(current.clone().flip_vertical());
            current = current.rotate_90();
        }

        let mut collection = PatternCollection::new(patterns);
        collection.deduplicate();
        collection
    }
}

impl PatternCollection {
    fn new(patterns: Vec<Pattern>) -> PatternCollection {
        PatternCollection { patterns }
    }

    fn deduplicate(&mut self) {
        self.patterns.sort();
        self.patterns.dedup_by(|a, b| a.matrix == b.matrix);
    }
}

fn can_place_pattern(grid: &Vec<Vec<bool>>, x: usize, y: usize, pattern: &Pattern) -> bool {
    for i in 0..3 {
        for j in 0..3 {
            if pattern.matrix[i][j] {
                if x + i >= grid.len() || y + j >= grid[0].len() || grid[x + i][y + j] {
                    return false;
                }
            }
        }
    }
    true
}

fn place_pattern(grid: &mut Vec<Vec<bool>>, x: usize, y: usize, pattern: &Pattern, value: bool) {
    for i in 0..3 {
        for j in 0..3 {
            if pattern.matrix[i][j] {
                grid[x + i][y + j] = value;
            }
        }
    }
}

fn get_collection_area(patterns: &Vec<(PatternCollection, usize)>) -> usize {
    patterns
        .iter()
        .map(|(collection, count)| {
            collection.patterns[0]
                .matrix
                .iter()
                .flatten()
                .filter(|&&b| b)
                .count()
                * count
        })
        .sum()
}

fn is_under_upper_bound(grid: &Vec<Vec<bool>>, patterns: &Vec<(PatternCollection, usize)>) -> bool {
    let upper_bound_area = patterns.iter().map(|(_, count)| count).sum::<usize>();

    // get first empty line
    let min_all_empty_column = grid
            .iter()
            .map(|column| column.iter().rev().position(|&b| b).unwrap_or(column.len()))
            .min()
            .unwrap();

    let empty_area = (grid.len() / 3) * (min_all_empty_column / 3);
    let is_true = upper_bound_area <= empty_area;

    // if is_true {
    //     println!(
    //         "Upper bound area {} >= empty area {}",
    //         upper_bound_area, empty_area
    //     );
    //     println!("min_all_empty_column: {}", min_all_empty_column);
    //     println!("Grid Length: {}", grid.len());

    //     print_grid(grid);
    // }

    return is_true;
}

fn is_possible(
    grid: &Vec<Vec<bool>>,
    patterns: &Vec<(PatternCollection, usize)>,
    x: usize,
    y: usize,
) -> bool {
    let collection_area = get_collection_area(patterns);

    let empty_area = grid
        .iter()
        .skip(y)
        .flatten()
        .skip(x)
        .filter(|&&b| !b)
        .count();

    collection_area <= empty_area
}

fn backtrack(
    grid: &mut Vec<Vec<bool>>,
    x: usize,
    y: usize,
    pattern_collections: &mut Vec<(PatternCollection, usize)>,
) -> bool {
    // println!("Backtracking at position ({}, {})", x, y);
    // print_grid(grid);

    if pattern_collections.iter().all(|&(_, count)| count == 0) {
        return true;
    }

    if x >= grid.len() {
        return backtrack(grid, 0, y + 1, pattern_collections);
    }

    if y >= grid[0].len() {
        return false;
    }

    if is_possible(grid, pattern_collections, x, y) == false {
        return false;
    }

    if is_under_upper_bound(grid, pattern_collections) == true {
        return true;
    }

    for collection_index in 0..pattern_collections.len() {
        for pattern_index in 0..pattern_collections[collection_index].0.patterns.len() {
            if pattern_collections[collection_index].1 == 0 {
                continue;
            }

            if can_place_pattern(
                grid,
                x,
                y,
                &pattern_collections[collection_index].0.patterns[pattern_index],
            ) {
                place_pattern(
                    grid,
                    x,
                    y,
                    &pattern_collections[collection_index].0.patterns[pattern_index],
                    true,
                );
                pattern_collections[collection_index].1 -= 1;

                if backtrack(grid, x + 3, y, pattern_collections) {
                    return true;
                }

                place_pattern(
                    grid,
                    x,
                    y,
                    &pattern_collections[collection_index].0.patterns[pattern_index],
                    false,
                );
                pattern_collections[collection_index].1 += 1;
            }
        }
    }

    backtrack(grid, x + 1, y, pattern_collections)
}

fn main() {
    let patterns = std::io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .take(30)
        .collect::<Vec<_>>()
        .join("\n")
        .split("\n\n")
        .map(|pattern| {
            let pattern = pattern.chars().skip(3).collect::<String>();

            let mut iter = pattern.split('\n').map(|row| row.chars().map(|c| c == '#'));

            let mut line_0 = iter.next().unwrap();
            let mut line_1 = iter.next().unwrap();
            let mut line_2 = iter.next().unwrap();
            [
                [
                    line_0.next().unwrap(),
                    line_0.next().unwrap(),
                    line_0.next().unwrap(),
                ],
                [
                    line_1.next().unwrap(),
                    line_1.next().unwrap(),
                    line_1.next().unwrap(),
                ],
                [
                    line_2.next().unwrap(),
                    line_2.next().unwrap(),
                    line_2.next().unwrap(),
                ],
            ]
        })
        .map(|matrix| Pattern::new(matrix).generate_group())
        .collect::<Vec<PatternCollection>>();

    let result = std::io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .map(|line| {
            // parse input
            // e.g.:"40x35: 47 32 44 34 35 33"
            let mut parts_iter = line.split(": ");
            let mut size_part_iter = parts_iter
                .next()
                .unwrap()
                .split('x')
                .map(|s| s.parse::<usize>().unwrap());

            let width = size_part_iter.next().unwrap();
            let height = size_part_iter.next().unwrap();

            let mut sizes_iter = parts_iter
                .next()
                .unwrap()
                .split(' ')
                .map(|s| s.parse::<usize>().unwrap());

            let sizes: [usize; 6] = [
                sizes_iter.next().unwrap(),
                sizes_iter.next().unwrap(),
                sizes_iter.next().unwrap(),
                sizes_iter.next().unwrap(),
                sizes_iter.next().unwrap(),
                sizes_iter.next().unwrap(),
            ];

            let grid = &mut vec![vec![false; height]; width];

            let mut patterns = patterns
                .clone()
                .into_iter()
                .zip(sizes.into_iter())
                .collect::<Vec<(PatternCollection, usize)>>();

            println!(
                "Attempting to solve grid of size {}x{} with pattern sizes {:?}",
                width, height, sizes
            );

            match backtrack(grid, 0, 0, &mut patterns) {
                true => 1,
                false => 0,
            }
        })
        .sum::<usize>();

    println!("{}", result);
}
