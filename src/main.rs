use rand::Rng;
use std::cmp::Ordering;
use std::io; // io module import from the standard library
fn main() {
    println!("Guess the number!");
    // bunu mut demeyince hata veriyor cunku gen_range fonksiyonu mutable bir referans istiyor, thread_rng ise immutable bir referans döndürüyor.
    //mutable yapmazsak gen_range fonksiyonunu kullanamayız.
    let mut random_number_generator = rand::thread_rng();
    let secret_number = random_number_generator.gen_range(1..=100);
    // let secret_number = rand::thread_rng().gen_range(1..=100);

    loop {
        println!("Please input your guess.");

        let mut guess = String::new(); // created an empty instance of a String

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        
        // let guess: u32 = guess.trim().parse().expect("Please type a number!");
        let guess: i32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => 
            { 
                println!("Please enter a valid number!");
                return;
            }
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}

//NOTES:
// io - input/output library
// std - standard library
// String is a type which is growable, UTF-8 encoded bit of text
// The :: syntax in the ::new line indicates that new() is an associated function of the String type.
/*
The & indicates that this argument is a reference, which gives you a way to let multiple parts
of your code access one piece of data without needing to copy that data into memory multiple
times. References are immutable by default. Hence, you need to write &mut guess rather
than &guess to make it mutable.
*/

/*
read_line also returns a Result value. Result is an enumeration, often called an enum, which is
a type that can be in one of multiple possible states. We call each possible state a variant.
*/

// binary crate(executable) VS. library crate(can’t be executed on its own)

// The specifier 0.8.5 in cargo.toml file is actually shorthand for ^0.8.5,
// which means any version that is at least 0.8.5 but below 0.9.0.
