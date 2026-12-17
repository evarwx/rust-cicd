fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn subtract(a: i32, b: i32) -> i32 {
    a - b
}

fn main() {
    println!("CI/CD Version 2.0");
    println!("Automatically deployed to Ubuntu WSL");
    println!("Addition: {}", add(10, 20));
    println!("Subtraction: {}", subtract(20, 10));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(10, 20), 30);
    }

    #[test]
    fn test_subtract() {
        assert_eq!(subtract(20, 10), 10);
    }
}
