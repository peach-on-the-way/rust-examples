impl std::error::Error for MyError {}

impl std::fmt::Display for MyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MyError::ReadLineError => write!(f, "Read line error"),
            MyError::NumberError => write!(f, "Number error"),
        }
    }
}

use std::io;

// enum Result<T, E> {
//     Ok(T),
//     Err(E),
// }

#[derive(Debug)]
enum MyError {
    ReadLineError,
    NumberError,
}

fn main() -> Result<(), MyError> {
    let mut buf = String::new();
    match io::stdin().read_line(&mut buf) {
        Ok(_) => {}
        Err(err) => {
            println!("{err}");
            return Err(MyError::ReadLineError);
        }
    }

    let number = match buf.trim().parse::<u32>() {
        Ok(number) => number,
        Err(err) => {
            println!("{err}");
            return Err(MyError::NumberError);
        }
    };

    println!("{number}");

    // println!("{:?}", MyError::NumberError); // -> NumberError

    Ok(())
}
