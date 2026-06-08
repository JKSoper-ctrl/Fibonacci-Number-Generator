use std::io;

fn main() {
    println!("What nth Fibonacci number would you like?");

    let mut n = String::new();

    io::stdin()
        .read_line(&mut n)
        .expect("Failed to read line");

    let n: u32 = match string_to_int32(n) {
        Ok(int) => int,
        Err(err) => {
            println!("Invalid n: ({err})");
            return;
        }
    };

    print!("The nth Fibonacci number is: {}", fibonacci(n));
}

fn string_to_int32(input_string: String) -> Result<u32, std::num::ParseIntError> {
    input_string.trim().parse()
}

fn fibonacci(n: u32) -> u32 {
    let mut n_and_n_plus_one: [u32; 2] = [0, 1];
    let mut current_n = 0;

    loop {
        if current_n == n {
            return n_and_n_plus_one[0];
        } else {
            n_and_n_plus_one = [n_and_n_plus_one[1], n_and_n_plus_one[0] + n_and_n_plus_one[1]];

            current_n = current_n + 1;
        }
    }
}