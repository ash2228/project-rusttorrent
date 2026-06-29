use std::sync::OnceLock;

#[derive(Debug)]
struct Config {
    info_hash: String
}

static CONFIG: OnceLock<Config> = OnceLock::new();

pub fn get_info_hash() -> &'static String {
    &CONFIG.get().unwrap().info_hash
}

pub fn set_info_hash(info_hash: String) {
   _ =  &CONFIG.set(Config { info_hash }).expect("info hash already been set");
}