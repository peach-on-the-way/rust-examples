use std::io;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut buf = String::new();
    io::stdin().read_line(&mut buf)?;
    let number = buf.trim().parse::<u32>()?;
    println!("{number}");

    Ok(())
}
