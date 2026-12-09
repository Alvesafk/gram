use crate::config;

pub struct Config {
    pub prompt: String,
}

impl Config {
    // TODO:The objective with this function is to build a config struct for the, it will
    // check if a config file exists in "HOME/.config/gram/<CONFIG JSON FILE>", if it does
    // exist using serde the file will be parsed and the values used for the Config struct,
    // if the file doesnt exist the default function will be called, creating a config with
    // the default values.
    pub fn build() -> Config {
        config::Config::default()
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            prompt: String::from(DEFAULT_PROMPT),
        }
    }
}

const DEFAULT_PROMPT: &str = "> ";
