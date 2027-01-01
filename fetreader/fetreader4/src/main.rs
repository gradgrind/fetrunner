mod fetxmlio;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let filepath = &args[1];
    let fet = fetxmlio::read(&filepath).unwrap();

    fetxmlio::write(&fet);
}
