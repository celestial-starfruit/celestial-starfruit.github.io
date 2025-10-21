use comrak::{Options, markdown_to_html};
use std::{ffi::OsStr, fs, path::PathBuf};

pub fn build_docs(content: &PathBuf, docs: &PathBuf) {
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
                    let html = markdown_to_html(contents.as_str(), &Options::default());
                    fs::write(docs_new, html).expect("Could not write to file");
                } else if let Ok(contents) = fs::read(&content_new) {
                    fs::write(docs_new, contents).expect("Could not write to file");
                }
            }
        }
    }
}
