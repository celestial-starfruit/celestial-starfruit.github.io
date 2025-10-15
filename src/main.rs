#![allow(unused_imports)]
use std::{
    env,
    ffi::OsStr,
    fs::{self, Metadata, metadata},
    path::PathBuf,
};

use comrak::{Options, markdown_to_html};
use maud::{DOCTYPE, PreEscaped, html};
use std::fs::File;

use tiny_http::{Response, Server};

pub fn main() {
    let address = "127.0.0.1:8080";
    println!("http://{}", address);

    let cwd: PathBuf = env::current_dir().expect("Could not get cwd");

    let content: PathBuf = cwd.clone().join("src").join("content");
    let docs: PathBuf = cwd.clone().join("docs");

    _ = fs::remove_dir_all(&docs);
    _ = fs::create_dir(&docs);

    build_docs(&content, &docs);

    let server = Server::http(address).unwrap();

    loop {
        let request = match server.recv() {
            Ok(rq) => rq,
            Err(e) => {
                println!("error: {}", e);
                continue;
            }
        };

        let str = request.url().to_owned().clone();
        let mut path = docs.clone().join(str.trim_start_matches("/"));

        if fs::exists(&path).unwrap_or_default()
            && metadata(&path).expect("Could not get metadata").is_dir()
        {
            path.push("index.html");
        }

        if let Ok(file) = File::open(&path) {
            _ = request.respond(Response::from_file(file));
        } else {
            _ = request.respond(Response::from_file(
                File::open(docs.clone().join("404.html")).unwrap(),
            ));
        };
    }
}

fn build_docs(content: &PathBuf, docs: &PathBuf) {
    if let Ok(files) = fs::read_dir(content) {
        for file in files {
            if let Ok(file) = file
                && let Ok(file_type) = file.file_type()
            {
                let content_new = content.clone().join(file.file_name());
                let mut docs_new = docs.clone().join(file.file_name());

                if file_type.is_dir() {
                    fs::create_dir(&docs_new).expect("Could not create folder");
                    build_docs(&content_new, &docs_new);
                } else if docs_new.extension().unwrap_or(OsStr::new("")) == "md"
                    && let Ok(contents) = fs::read_to_string(&content_new)
                {
                    docs_new.set_extension("html");
                    let html = comrak::markdown_to_html(contents.as_str(), &Options::default());
                    fs::write(docs_new, html).expect("Could not write to file");
                } else if let Ok(contents) = fs::read(&content_new) {
                    fs::write(docs_new, contents).expect("Could not write to file");
                }
            }
        }
    }
}
