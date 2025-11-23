use std::io;
use std::io::Write;

fn main() {
    println!("Hello, world Vietnam!");
    print!("Please enter a number: ");
    io::stdout().flush().unwrap();
    let mut num = String::new();
    io::stdin().read_line(&mut num).unwrap();
    println!("You entered: {}", num);
}
