use std::{env, fs, path::PathBuf};

mod art;
mod blog;
mod build;
mod celeste;
mod index;
mod programs;
mod server;
mod wrap;

use server::host_server;

pub fn main() {
    let cwd: PathBuf = env::current_dir().expect("Could not get cwd");

    let source: PathBuf = cwd.join("src");

    let docs: PathBuf = cwd.join("docs");
    let data: PathBuf = source.join("data");
    let content: PathBuf = source.join("content");

    _ = fs::remove_dir_all(&docs);
    _ = fs::create_dir(&docs);

    build::build_docs(&content, &docs);
    index::generate_index(&data, &docs);
    programs::generate_programs(&data, &docs);
    celeste::generate_celeste(&data, &docs);
    art::generate_art(&source, &docs);
    blog::generate_blog(&source, &docs);

    host_server(&docs);
}
