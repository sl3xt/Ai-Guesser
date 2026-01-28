use std::cmp::Ordering;
use std::io;

use rand::Rng;

fn main() {
    println!("Guess a number between 1 and 100!");

    println!("Please input your guess");
    let mut guess = String::new();
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read input");

    let guess: u32 = guess.trim().parse()
        .expect("Please input a number");

    let mut min = 1;
    let mut iterations = 0;

    println!("Please input maximum of range");
    let mut max = String::new();
    io::stdin()
        .read_line(&mut max)
        .expect("Failed to read input");

    let mut max: u32 = max.trim().parse()
        .expect("Please input a number");

    loop {
        iterations += 1;
        let ai_guess = rand::rng().random_range(min..=max);

        println!("Ai guessed {ai_guess}");

        match ai_guess.cmp(&guess) {
            Ordering::Less => {
                min = ai_guess;
                println!("Minimum of check range set to {min}");
            },
            Ordering::Greater => {
                max = ai_guess;
                println!("Maximum of check range set to {max}");
            },
            Ordering::Equal => {
                println!("Ai guessed your number in {iterations} attempts!");
                break;
            }
        };
    }
}
