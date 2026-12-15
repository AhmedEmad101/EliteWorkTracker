#[cfg(test)]
mod tests {
    use argon2::{password_hash::PasswordHasher, Argon2};

    #[test]
    fn print_dev_hash() {
        let password = "12345678";
        let hash = Argon2::default()
            .hash_password(password.as_bytes())
            .expect("failed to hash password")
            .to_string();

        println!("\nPASSWORD: {password}\nHASH: {hash}\n");
    }
}