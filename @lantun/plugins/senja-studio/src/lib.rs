//! Senja Studio: a theme with its own controls, and a little of everything a plugin can do without
//! reaching outside the app. Each part has its own file: [`theme`], [`sound`], [`lyrics`],
//! [`panel`].

mod lyrics;
mod panel;
mod sound;
mod theme;

use lantun_plugin_api::{export_plugin, Action, Command, Event, Plugin, Reply, Track};
use serde::{Deserialize, Serialize};

/// What is kept between events, as JSON.
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub palette: String,
    pub radius: f32,
    pub glass: f32,
    pub art: f32,
    pub mood: String,
    pub skip: bool,
    pub greet: bool,
    pub chorus: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            palette: "senja".into(),
            radius: 14.0,
            glass: 14.0,
            art: 28.0,
            mood: "asli".into(),
            skip: false,
            greet: false,
            chorus: true,
        }
    }
}

const SKIP: [&str; 3] = ["(sped up)", "nightcore", "(slowed"];

pub struct SenjaStudio;

impl Plugin for SenjaStudio {
    fn handle(event: Event, state: &str) -> Reply {
        let mut s: Settings = serde_json::from_str(state).unwrap_or_default();
        let mut reply = match event {
            Event::Load => Reply {
                commands: vec![
                    command("settings", "Senja Studio: pengaturan"),
                    command("card", "Salin kartu lagu"),
                    command("palette", "Senja Studio: palet berikutnya"),
                    command("pause", "Senja Studio: jeda atau putar"),
                ],
                vars: Some(theme::vars(&s)),
                ..Reply::default()
            },
            Event::Run { command, track } => run(&mut s, &command, track),
            Event::TrackChanged { track } => song(&s, &track),
            Event::Panel { .. } => Reply { panel: Some(panel::draw(&s)), ..Reply::default() },
            Event::Input { id, value, .. } => panel::input(&mut s, &id, &value),
            Event::Lyrics { lines, .. } if s.chorus => {
                Reply { notes: Some(lyrics::mark_chorus(&lines)), ..Reply::default() }
            }
            _ => Reply::default(),
        };
        reply.state = serde_json::to_string(&s).ok();
        reply
    }
}

fn command(id: &str, title: &str) -> Command {
    Command { id: id.into(), title: title.into() }
}

fn toast(message: impl Into<String>) -> Action {
    Action::Toast { message: message.into() }
}

fn run(s: &mut Settings, command: &str, track: Option<Track>) -> Reply {
    match command {
        "settings" => Reply { actions: vec![Action::OpenPanel], ..Reply::default() },
        "card" => Reply {
            actions: match track {
                Some(t) => vec![Action::Copy { text: card(&t) }, toast("Kartu lagu disalin")],
                None => vec![toast("Belum ada lagu")],
            },
            ..Reply::default()
        },
        "palette" => {
            s.palette = theme::next(&s.palette).into();
            Reply { vars: Some(theme::vars(s)), ..Reply::default() }
        }
        "pause" => Reply { actions: vec![Action::TogglePause], ..Reply::default() },
        _ => Reply::default(),
    }
}

fn song(s: &Settings, t: &Track) -> Reply {
    let title = t.title.to_lowercase();
    let actions = if s.skip && SKIP.iter().any(|w| title.contains(w)) {
        vec![toast(format!("Dilewati: {}", t.title)), Action::Skip]
    } else if s.greet {
        vec![toast(format!("{} oleh {}", t.title, t.artist))]
    } else {
        Vec::new()
    };
    Reply { actions, ..Reply::default() }
}

fn card(t: &Track) -> String {
    let album = t.album.as_deref().map(|a| format!("\nAlbum: {a}")).unwrap_or_default();
    format!("♪ {}\nOleh {}{album}", t.title, t.artist)
}

export_plugin!(SenjaStudio);

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(event: Event, state: &str) -> Reply {
        SenjaStudio::handle(event, state)
    }

    #[test]
    fn a_choice_is_kept_and_changes_the_colours() {
        let pick = Event::Input { id: "palette".into(), value: "laut".into(), track: None };
        let reply = ask(pick, "");
        let kept = reply.state.unwrap();
        assert!(kept.contains("\"palette\":\"laut\""));
        assert_eq!(ask(Event::Load, &kept).vars.unwrap()["--primary"], "#5fb8c9");
    }

    #[test]
    fn a_mood_sets_the_sound_and_skipping_is_off_until_asked() {
        let mood = Event::Input { id: "mood".into(), value: "hangat".into(), track: None };
        assert!(matches!(ask(mood, "").actions[..], [Action::Audio { .. }]));
        let sped = Event::TrackChanged { track: Track { title: "x (Sped Up)".into(), ..Track::default() } };
        assert!(ask(sped.clone(), "").actions.is_empty());
        assert!(ask(sped, r#"{"skip":true}"#).actions.contains(&Action::Skip));
    }
}
