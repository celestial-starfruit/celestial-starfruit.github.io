use crate::programs::get_programs;
use crate::wrap::wrap_code;
use maud::html;
use std::{fs, path::PathBuf};

pub fn generate_index(data: &PathBuf, docs: &PathBuf) -> () {
    let docs_new = docs.clone().join("index.html");
    let a = html! {
        p {
            r#"
            hii there world! I'm celestial starfruit/maya (she/they),
            currently a computer science student at university.
            interests tend to jump to a new thing every month
            (umineko, prettiest platypus, rainworld, hollow knight, rain the webcomic)
            but tend to return to celeste after enough time passes.
            "#
        }
        img src="/frozen-pasta.jpg";
        div class = "program-grid" {
            @for program in (get_programs(&data).iter().take(3)) {
                (program)
            }
        }
    };
    let a = wrap_code(a.into_string());
    fs::write(docs_new, a).expect("Could not write to file");
}
