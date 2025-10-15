use maud::{DOCTYPE, PreEscaped, html};

const TABS: [&'static str; 6] = ["Home", "Coding", "Music", "Art", "Celeste", "Blog"];

pub fn wrap_code(content: String) -> String {
    html! {
        (DOCTYPE)
        html {
            head {
                link rel="stylesheet" href="style.css";
            }
            body {
                ul {
                    @for tab in &TABS {
                        li { a href = (tab) { (tab) } }
                    }
                }
                (PreEscaped(content))
            }
        }

    }
    .into_string()
}
