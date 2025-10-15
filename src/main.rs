use std::{env, fs, path::PathBuf};

mod build;
mod index;
mod server;
mod wrap;

use build::build_docs;
use index::generate_index;
use server::host_server;
// use maud::{DOCTYPE, PreEscaped, html};

pub fn main() {
    let cwd: PathBuf = env::current_dir().expect("Could not get cwd");

    let content: PathBuf = cwd.clone().join("src").join("content");
    let docs: PathBuf = cwd.clone().join("docs");

    _ = fs::remove_dir_all(&docs);
    _ = fs::create_dir(&docs);

    build_docs(&content, &docs);
    generate_index(&content);

    host_server(&docs);
}
