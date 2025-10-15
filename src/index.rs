use crate::wrap::wrap_code;
use maud::html;
use std::{fs, path::PathBuf};

pub fn generate_index(content: &PathBuf) -> () {
    let content_new = content.clone().join("index.html");
    let a = html! {
        h1 { "Hello world" }
        p {
            "Paragraph"
        }
        img src="/frozen-pasta.jpg";
    }
    .into_string();
    let a = wrap_code(a);
    println!("{:?}", a);
    fs::write(content_new, a).expect("Could not write to file");
}
