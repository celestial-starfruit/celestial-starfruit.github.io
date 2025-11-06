use crate::wrap::wrap_code;
use chrono::DateTime;
use chrono::offset::Utc;
use comrak::{Options, markdown_to_html};
use maud::html;
use std::{fs, path::PathBuf};

pub fn generate_blog(data: &PathBuf, content: &PathBuf) -> () {
    let content_new = content.clone().join("blog.html");
    let art_source_path = data.join("blogs");
    let art_out_path = content.join("blogs");
    fs::create_dir(&art_out_path).expect("Could not create folder");

    let mut paths: Vec<(String, String)> = Vec::new();
    // let mut paths: Vec<String> = Vec::new();

    if let Ok(files) = fs::read_dir(&art_source_path) {
        for file in files {
            if let Ok(file) = file {
                let source = art_source_path.join(file.file_name());
                let mut destination = art_out_path.join(file.file_name());

                _ = destination.set_extension("html");
                let name = destination.file_stem().unwrap().to_str().unwrap();

                if let Ok(contents) = fs::read_to_string(&source) {
                    let metadata = fs::metadata(&source).unwrap();

                    let created: DateTime<Utc> = metadata.created().unwrap().into();
                    let created_string = created.format("%d/%m/%Y %T");

                    let updated: DateTime<Utc> = metadata.modified().unwrap().into();
                    let updated_string = updated.format("%d/%m/%Y %T");

                    let html = markdown_to_html(
                        &(format!(
                            "Created: {}\n\nUpdated: {}\n",
                            created_string, updated_string
                        ) + contents.as_str()),
                        &Options::default(),
                    );

                    let wrapped = wrap_code(html);

                    fs::write(destination.clone(), wrapped).expect("Could not write to file");

                    paths.push((
                        destination
                            .file_name()
                            .unwrap()
                            .to_str()
                            .unwrap()
                            .to_string(),
                        name.to_string(),
                    ));
                }
            }
        }
    }

    let a = html! {
        p {
           "this is allegedly where I can write blogs, don't expect much"
        }
        div class = "grid" {
            @for path in (paths) {
                a href= {"/blogs/" (path.0)} {(path.1)};
            }
        }
    };
    let a = wrap_code(a.into_string());
    fs::write(content_new, a).expect("Could not write to file");
}
