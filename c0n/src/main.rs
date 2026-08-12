use std::io;
mod celsius;
mod farenheit;
mod kelvin;

enum BaseUnit {}

fn main() -> io::Result<()> {
    let mut convertion_type = String::new();

    println!("\nSelect a unit to convert from:");
    io::stdin().read_line(&mut convertion_type)?;

    println!("You typed: {}", convertion_type.trim());

    Ok(())
}
