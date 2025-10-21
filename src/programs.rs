use crate::wrap::wrap_code;
use maud::{Markup, Render, html};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

pub fn get_programs(data: &PathBuf) -> Vec<Program> {
    let data = fs::read_to_string(data.join("programs.json")).unwrap();
    serde_json::from_str(&data).unwrap()
}

pub fn generate_programs(data: &PathBuf, content: &PathBuf) -> () {
    let content_new = content.clone().join("programs.html");
    let a = html! {
        p {
            "This is a list of programs that I am proud of!"
        }
        div class = "grid" {
            @for program in (get_programs(&data)) {
                (program)
            }
        }
    };
    let a = wrap_code(a.into_string());
    fs::write(content_new, a).expect("Could not write to file");
}

#[derive(Serialize, Deserialize)]
pub struct Program {
    name: String,
    link: String,
    description: String,
    languages: Vec<String>,
}

impl Render for Program {
    fn render(&self) -> Markup {
        html! {
            div class = "program" {
                h1 {
                    a href=(&self.link) {(&self.name)}
                }
                p {
                    (&self.description)
                }
                @for language in (&self.languages) {
                    div class = "language" {
                        (language)
                    }
                }
            }
        }
    }
}
