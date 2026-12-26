//! The smallest useful plugin: one command and one filter. Start here.

use lantun_plugin_api::{export_plugin, Action, Command, Event, Plugin, Reply, Track};

/// Titles with any of these are passed over. Change the list and rebuild.
const SKIP: [&str; 2] = ["(sped up)", "nightcore"];

pub struct NowPlaying;

impl Plugin for NowPlaying {
    fn handle(event: Event, _state: &str) -> Reply {
        match event {
            Event::Load => Reply {
                commands: vec![Command { id: "copy".into(), title: "Salin lagu yang diputar".into() }],
                ..Reply::default()
            },
            Event::Run { command, track } if command == "copy" => Reply {
                actions: match track {
                    Some(t) => vec![
                        Action::Copy { text: line(&t) },
                        Action::Toast { message: format!("Disalin: {}", line(&t)) },
                    ],
                    None => vec![Action::Toast { message: "Belum ada lagu".into() }],
                },
                ..Reply::default()
            },
            Event::TrackChanged { track } if unwanted(&track.title) => Reply {
                actions: vec![
                    Action::Toast { message: format!("Dilewati: {}", track.title) },
                    Action::Skip,
                ],
                ..Reply::default()
            },
            _ => Reply::default(),
        }
    }
}

fn line(t: &Track) -> String {
    format!("{} - {}", t.artist, t.title)
}

fn unwanted(title: &str) -> bool {
    let title = title.to_lowercase();
    SKIP.iter().any(|s| title.contains(s))
}

export_plugin!(NowPlaying);
