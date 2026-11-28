use std::io;

fn fibonacci(n: u32) -> u64 {
    if n == 0 {
        return 0;
    }
    let mut prev = 0;
    let mut curr = 1;
    for _ in 1..n {
        let next = prev + curr;
        prev = curr;
        curr = next;
    }
    curr
}

// fib(94) は u64 の最大値を超える
const MAX_N: u32 = 93;

fn main() {
    loop {

        println!("何番目のフィボナッチ数を求めますか？");
        
        let mut n = String::new();
        
        io::stdin()
        .read_line(&mut n)
        .expect("Failed to read line");
        
        let n: u32 = match n.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        
        if n > MAX_N {
            println!("{MAX_N} 以下で入力してください");
            continue;
        }

        println!("fib({n}) = {}", fibonacci(n));
        break;
    }
}