use std::{cmp::Ordering, io};
use rand::Rng;

fn main() {
    println!("Guess the number!");
    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop {
        
    
    println!("Enter the guess number.");

    let mut guess = String::new();

    io::stdin().read_line(&mut guess).expect("Failed to guess");

    let guess: u32 = match guess.trim().parse() {
        Ok(num) => num,
        Err(_) => continue
    };   

    println!("Your guessing number {guess}");
    match  guess.cmp(&secret_number) {
        Ordering::Greater => println!("The number is Too big!"),
        Ordering::Equal =>  {
            println!("you guess it right. You Win!");
            break;
        }
        Ordering::Less => println!("The number is Too less!")
    }
}
}
