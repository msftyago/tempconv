use std::{io, process::exit};

#[derive(Debug)]
enum Ops {
    FromCelsius,
    FromFarenheit,
    FromKelvin,
}

fn to_farenheit(input: f64, ops: Ops) -> f64 {
    match ops {
        Ops::FromCelsius => (input * 1.8) + 32.0,
        Ops::FromKelvin => ((input - 273.15) * 1.8) + 32.0,
        Ops::FromFarenheit => input,
    }
}

fn to_celsius(input: f64, ops: Ops) -> f64 {
    match ops {
        Ops::FromFarenheit => (input - 32.0) / 1.8,
        Ops::FromKelvin => input - 273.15,
        Ops::FromCelsius => input,
    }
}

fn to_kelvin(input: f64, ops: Ops) -> f64 {
    match ops {
        Ops::FromCelsius => input + 273.15,
        Ops::FromFarenheit => ((input - 32.0) / 1.8) + 273.15,
        Ops::FromKelvin => input,
    }
}

fn main() -> io::Result<()> {
    let mut buffer = String::new();

    println!("\nSelect a unit to convert from:");
    println!("C: Celsius\nF: Farenheit\nK:. Kelvin");
    io::stdin().read_line(&mut buffer)?;

    let ops_selection = match buffer.as_str().trim().to_lowercase().as_str() {
        "c" => Ops::FromCelsius,
        "f" => Ops::FromFarenheit,
        "k" => Ops::FromKelvin,
        _ => {
            eprintln!("No operation");
            exit(1);
        }
    };

    dbg!(ops_selection);

    let mut buffer: String = String::from("");
    println!("Enter: ");
    io::stdin().read_line(&mut buffer)?;

    let buffer = buffer.trim();

    let buffer_float = match buffer.parse::<f64>() {
        Ok(val) => val,
        Err(err) => {
            eprintln!("Couldn't parse the number: {:?}", err);
            exit(1);
        }
    };
    Ok(())
}
