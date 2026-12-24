fn greeting() -> String {
    String::from("Hello from calendar!")
}

fn main() {
    println!("{}", greeting());
}

#[cfg(test)]
mod tests {
    use super::greeting;

    #[test]
    fn greets() {
        assert!(greeting().contains("calendar"));
    }
}
