use std::io;
use std::cmp::Ordering;

use rand::Rng;

fn main() {
    println!("Guess a number!");

    //generate a secret number
    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop{
        println!("Please input a guess number: ");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("failed to read the guess");

        println!("You guessed: {guess}");
        let guess: u32 =match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        //match user input with the random generated number
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Opps!! Too small"),
            Ordering::Greater => println!("Ohh! Too large"),
            Ordering::Equal => {
                println!("Hurray!! You win");
                break;
            }
        }      
    }

}

