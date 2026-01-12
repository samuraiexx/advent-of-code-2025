fn dag_dfs(
    node: &str,
    adjacency_list: &std::collections::HashMap<String, Vec<String>>,
    visited: &mut std::collections::HashMap<String, (u64, u64, u64, u64)>,
) -> (u64, u64, u64, u64) {
    // All, With FFT, With DAC, With both
    if node == "out" {
        return (1, 0, 0, 0);
    }

    if let Some(&state) = visited.get(node) {
        return state;
    }

    let has_fft = node == "fft";
    let has_dac = node == "dac";

    let result = adjacency_list
        .get(node)
        .unwrap_or(&Vec::new())
        .iter()
        .map(|neighbor| dag_dfs(neighbor, adjacency_list, visited))
        .map(|(all, fft, dac, both)| match (has_fft, has_dac) {
            (true, true) => unreachable!(),
            (false, false) => (all, fft, dac, both),
            (true, false) => (all, all, dac, dac),
            (false, true) => (all, fft, all, fft),
        })
        .reduce(|a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2, a.3 + b.3))
        .unwrap_or((0, 0, 0, 0));

    visited.insert(node.to_string(), result);

    result
}

fn main() {
    let adjacency_list =
        std::io::stdin()
            .lines()
            .fold(std::collections::HashMap::new(), |mut map, line| {
                let line = line.unwrap();
                let mut line = line.split(':');

                map.insert(
                    line.next().unwrap().to_string(),
                    line.next()
                        .unwrap()
                        .trim()
                        .split(' ')
                        .map(|next| next.to_string())
                        .collect::<Vec<String>>(),
                );

                map
            });

    let mut visited = std::collections::HashMap::new();
    let result = dag_dfs(&"svr", &adjacency_list, &mut visited);

    println!("{:?}", result);
}
