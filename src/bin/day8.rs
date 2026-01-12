fn dist_2(a: &(i64, i64, i64), b: &(i64, i64, i64)) -> i64 {
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    let dz = a.2 - b.2;

    dx * dx + dy * dy + dz * dz
}

struct DSU {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl DSU {
    fn new(n: usize) -> Self {
        DSU {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    fn join(&mut self, x: usize, y: usize) {
        let mut root_x = self.find(x);
        let mut root_y = self.find(y);

        if root_x == root_y {
            return;
        }

        if self.size[root_x] < self.size[root_y] {
            std::mem::swap(&mut root_x, &mut root_y);
        }

        self.parent[root_y] = root_x;
        self.size[root_x] += self.size[root_y];
    }
}

fn main() {
    let points = std::io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .map(|line| {
            let mut elements = line.split(',').map(|s| s.parse::<i64>().unwrap());

            (
                elements.next().unwrap(),
                elements.next().unwrap(),
                elements.next().unwrap(),
            )
        })
        .collect::<Vec<(i64, i64, i64)>>();

    let mut heap = std::collections::BinaryHeap::from_iter(points.iter().enumerate().flat_map(
        |(index_1, point_1)| {
            points
                .iter()
                .enumerate()
                .filter(move |(index_2, _)| *index_2 < index_1)
                .map(move |(index_2, &point_2)| (dist_2(&point_1, &point_2), index_1, index_2))
                .map(|x| std::cmp::Reverse(x))
        },
    ));

    let mut dsu = DSU::new(points.len());

    let joins = if heap.len() > 1000 { 1000 } else { 10 };

    (0..joins).for_each(|_| {
        let std::cmp::Reverse((_, index_1, index_2)) = heap.pop().unwrap();
        dsu.join(index_1, index_2);
    });

    let mut parents = dsu
        .parent
        .iter()
        .collect::<std::collections::HashSet<_>>()
        .iter()
        .map(|x| dsu.size[**x])
        .collect::<Vec<usize>>();

    parents.sort_by(|a, b| b.cmp(a));

    let result = parents.iter().take(3).fold(1, |acc, x| acc * x);

    println!("Result: {}", result);
}
