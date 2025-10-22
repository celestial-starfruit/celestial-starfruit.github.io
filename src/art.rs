use crate::wrap::wrap_code;
use maud::html;
use std::{fs, path::PathBuf};

// pub fn get_programs(data: &PathBuf) -> Vec<Program> {
//     let data = fs::read_to_string(data.join("programs.json")).unwrap();
//     serde_json::from_str(&data).unwrap()
// }

pub fn generate_art(data: &PathBuf, content: &PathBuf) -> () {
    let content_new = content.clone().join("art.html");
    let art_source_path = data.join("art");
    let art_out_path = content.join("art");
    fs::create_dir(&art_out_path).expect("Could not create folder");

    let mut paths: Vec<String> = Vec::new();

    if let Ok(files) = fs::read_dir(&art_source_path) {
        for file in files {
            if let Ok(file) = file {
                let source = art_source_path.join(file.file_name());
                let destination = art_out_path.join(file.file_name());

                if let Ok(contents) = fs::read(source) {
                    fs::write(destination, contents).expect("Could not write to file");

                    paths.push(file.file_name().into_string().unwrap());
                }
            }
        }
    }

    let a = html! {
        p {
           "this is all the art I have made. i haven\'t done much."
        }
        div class = "grid" {
            @for path in (paths) {
                img src= {"/art/" (path) } width="100%";
            }
        }
    };
    let a = wrap_code(a.into_string());
    fs::write(content_new, a).expect("Could not write to file");
}
