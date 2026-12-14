use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=lua");
    let mut templates =
        String::from("fn template(name: &str) -> Option<&'static str> { match name {\n");
    for entry in fs::read_dir("lua").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|s| s == "lua") {
            let name = path.file_stem().unwrap().to_str().unwrap();
            templates.push_str(&format!("{name:?} => Some(include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/lua/{name}.lua\"))),\n"));
        }
    }
    templates.push_str("_ => None }}\n");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("templates.rs"),
        templates,
    )
    .unwrap();
}
