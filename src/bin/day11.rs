fn dag_dfs(
    node: &str,
    adjacency_list: &std::collections::HashMap<String, Vec<String>>,
    visited: &mut std::collections::HashMap<String, u32>,
) -> u32 {
    if node == "out" {
        return 1;
    }

    if let Some(&state) = visited.get(node) {
        return state;
    }

    let result = adjacency_list
        .get(node)
        .unwrap_or(&Vec::new())
        .iter()
        .map(|neighbor| dag_dfs(neighbor, adjacency_list, visited))
        .sum::<u32>();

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
                        .split(' ')
                        .map(|next| next.to_string())
                        .collect::<Vec<String>>(),
                );

                map
            });

    let mut visited = std::collections::HashMap::new();
    let result = dag_dfs(&"you", &adjacency_list, &mut visited);

    println!("{}", result);
}
