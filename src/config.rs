pub struct Config {
    pub prompt: String,
}

impl Config {
    pub fn build(prompt: &str) -> Config {
        Config {
            prompt: String::from(prompt),
        }
    }
}
