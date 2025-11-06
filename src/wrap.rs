use maud::{DOCTYPE, PreEscaped, html};

const TABS: [&'static str; 6] = ["index", "programs", "music", "art", "celeste", "blog"];

pub fn wrap_code(content: String) -> String {
    html! {
        (DOCTYPE)
        html {
            head {
                link rel="stylesheet" href="/style.css";
            }
            body {
                ul class = "titlebar" {
                    @for tab in &TABS {
                        li class = "titleOption" { a href = {"/" (tab) ".html"} { (tab) } }
                    }
                }
                (PreEscaped(content))
            }
        }

    }
    .into_string()
}
