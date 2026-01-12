fn main() {
    // Get input in the form A-B,C-D,E-F...
    let result: i64 = std::io::stdin()
        .lines()
        .next()
        .unwrap()
        .unwrap()
        .split(',')
        .map(|pair| {
            let mut nums = pair.split('-').map(|x| x.parse::<i64>().unwrap());
            let a = nums.next().unwrap();
            let b = nums.next().unwrap();
            println!("Pair: {}-{}", a, b);
            return (a, b);
        })
        .map(|(a, b)| {
            let mut sum= 0;

            for i in a..=b {
                let str = i.to_string();
                if (str.len() % 2) != 0 {
                    continue;
                }
                for j in 0..str.len() / 2 {
                    if str.chars().nth(j).unwrap() != str.chars().nth(str.len() / 2 + j).unwrap() {
                        break;
                    }

                    if j == str.len() / 2 - 1 {
                        println!("Found number: {}", str);
                        sum += i;
                    }
                }
            }

            return sum;
        })
        .sum();

    println!("Result: {}", result);
}
