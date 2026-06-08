use std::io;
use std::io::Write;

fn calculate(a:f64, op:&str, b:f64) -> Result<f64, String> {
    match op{
        "+" => Ok(a+b),
        "-" => Ok(a-b),
        "*" => Ok(a*b),
        "/" => {
            if b == 0.0 {
                Err("Divison by zero".to_string())
            } else {
                Ok(a/b)
            }
        }
        _ => Err(format!("Unknown operator: {}", op)),
    }
}
fn main() {
    println!("Rust Calculator - type 'quit' to exit");
    println!("Format: <number> <op> <number> e.g.10 / 3");
    loop {
        let mut input = String::new();

        io::stdout().flush().unwrap();

        io::stdin() 
            .read_line(&mut input)
            .expect("Failed to read input");

        let input = input.trim();
        if input =="quit" || input == "q" {break;}
        if input.is_empty() {continue;}

        let parts: Vec<&str> = input.split_whitespace().collect();
        if parts.len() != 3 {
            eprintln!("Error: expected format '3 + 4'");
            return;
        }
        let (Ok(a), Ok(b)) = (parts[0].parse::<f64>(), parts[2].parse::<f64>()) else {
        eprintln!("Invalid numbers"); continue;
    };
    
    match calculate(a, parts[1], b) {
        Ok(v) => println!("{}", v),
        Err(e) => eprintln!("Error: {}", e)
        }
    }println!("Bye!");
}
#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_addition() {
    assert_eq!(calculate(2.0, "+", 3.0), Ok(5.0));
    }
    #[test]
    fn test_division_by_zero() {
        assert!(calculate(5.0, "/", 0.0).is_err());
    }
    #[test]
    fn test_float_precision() {
        let result = calculate(0.1, "+", 0.2).unwrap();
        assert!((result - 0.3).abs()< 1e-10);
    }
}
