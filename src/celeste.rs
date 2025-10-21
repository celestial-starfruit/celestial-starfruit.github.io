use crate::wrap::wrap_code;
use maud::{Markup, Render, html};
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, fs, path::PathBuf};

pub fn get_celeste(data: &PathBuf) -> Vec<Map> {
    let data = fs::read_to_string(data.join("celeste.json")).unwrap();
    let mut a = serde_json::from_str::<Vec<Map>>(&data).unwrap();
    a.sort_by(|a, b| a.cmp(b));
    a
}

pub fn generate_celeste(data: &PathBuf, content: &PathBuf) -> () {
    let content_new = content.clone().join("celeste.html");
    let a = html! {
        p {
            "This is a list of hardlist celeste maps that I have cleared/started/am interested in clearing"
        }
        table style="width:70%;
        margin-left: auto;
        margin-right: auto;" {
            th style="width: 40%" {
                h3 {
                    "Name"
                }
            }
            th style="width: 10%" {
                h3 {
                    "Difficulty"
                }
            }
            th style="width: 20%" {
                h3 {
                    "Rooms cleared"
                }
            }

            @for map in (get_celeste(&data)) {
                (map)
            }
        }
    };
    let a = wrap_code(a.into_string());
    fs::write(content_new, a).expect("Could not write to file");
}

#[derive(Serialize, Deserialize, PartialEq, PartialOrd, Eq)]
pub struct Map {
    name: String,
    link: String,
    difficulty: u32,
    rooms_completed: u32,
    rooms_total: u32,
    rooms_fc_completed: Option<u32>,
    rooms_fc_total: Option<u32>,
}

enum Completion {
    Unstarted,
    Started,
    Finished,
    FinishedFC,
}

fn get_completion(map: &Map) -> Completion {
    if map.rooms_completed == 0 {
        return Completion::Unstarted;
    }

    if let Some(rooms_fc_completed) = map.rooms_fc_completed
        && let Some(rooms_fc_total) = map.rooms_fc_total
        && rooms_fc_completed == rooms_fc_total
    {
        return Completion::FinishedFC;
    }

    if map.rooms_completed == map.rooms_total {
        return Completion::Finished;
    }

    Completion::Started
}

impl Render for Map {
    fn render(&self) -> Markup {
        let colour = match get_completion(self) {
            Completion::Unstarted => "lightcoral",
            Completion::Started => "orange",
            Completion::Finished => "lightgreen",
            Completion::FinishedFC => "palegoldenrod",
        };

        html! {
            tr style = {"background-color:" (colour)} {
                th {
                    a href=(&self.link) {(&self.name)}
                }
                th {
                    (&self.difficulty) "*"
                }
                th {
                    @if let Some(rooms_fc_completed) = &self.rooms_fc_completed && let Some(rooms_fc_total) = &self.rooms_fc_total {
                        (&self.rooms_completed) "/" (&self.rooms_total) " (" (rooms_fc_completed) "/" (rooms_fc_total) ")"
                    } @else {
                        (&self.rooms_completed) "/" (&self.rooms_total)
                    }
                }
            }
        }
    }
}

impl Ord for Map {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self.difficulty > other.difficulty {
            Ordering::Less
        } else if self.difficulty == other.difficulty {
            self.name.cmp(&other.name)
        } else {
            Ordering::Greater
        }
    }
}
