fn is_silly_with_size(s: &str, size: usize) -> bool {
    if s.len() % size != 0 {
        return false;
    }

    for i in (size..s.len()).step_by(size) {
        if s[..size] != s[i..i + size] {
            return false;
        }
    }
    
    return true;
}

fn is_silly(val: i64) -> bool {
    let s = val.to_string();

    for i in 1..=s.len() / 2 {
        if is_silly_with_size(&s, i) {
            println!("Silly: {} with size {}", s, i);
            return true;
        }
    }

    return false;
}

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
            let mut sum = 0;

            for i in a..=b {
                if is_silly(i)
                {
                    sum += i;
                }
            }

            return sum;
        })
        .sum();

    println!("Result: {}", result);
}
