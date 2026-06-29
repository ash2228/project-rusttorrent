use std::env::args;

pub fn get_cleaned_input() -> String {
    let args: Vec<String> = args().collect();
    if (args.len() < 2) {
        panic!("Usage: {} <file>", args[0]);
    }
    args[1].trim_matches('"').trim_matches('\'').to_string()
}