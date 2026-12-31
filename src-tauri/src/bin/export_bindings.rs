use std::path::PathBuf;

fn main() {
    let out = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(notego_desktop_lib::default_bindings_path);
    notego_desktop_lib::export_bindings(&notego_desktop_lib::builder(), &out);
    println!("generated {}", out.display());
}
