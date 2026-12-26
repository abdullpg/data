//! The controls shown under the plugin in Settings.

use lantun_plugin_api::{Action, Choice, Reply, Widget};

use crate::{sound, theme, Settings};

fn choices<'a>(pairs: impl Iterator<Item = (&'a str, &'a str)>) -> Vec<Choice> {
    pairs.map(|(value, label)| Choice { value: value.into(), label: label.into() }).collect()
}

fn slider(id: &str, label: &str, max: f32, value: f32) -> Widget {
    Widget::Slider { id: id.into(), label: label.into(), min: 0.0, max, step: 1.0, value }
}

fn toggle(id: &str, label: &str, on: bool) -> Widget {
    Widget::Toggle { id: id.into(), label: label.into(), on }
}

pub fn draw(s: &Settings) -> Vec<Widget> {
    vec![
        Widget::Heading { text: "Tampilan".into() },
        Widget::Choice {
            id: "palette".into(),
            label: "Palet".into(),
            value: s.palette.clone(),
            options: choices(theme::PALETTES.iter().map(|p| (p.0, p.1))),
        },
        slider("radius", "Sudut", 24.0, s.radius),
        slider("glass", "Kaca buram", 30.0, s.glass),
        slider("art", "Gambar latar", 60.0, s.art),
        Widget::Divider,
        Widget::Heading { text: "Suara".into() },
        Widget::Choice {
            id: "mood".into(),
            label: "Suasana".into(),
            value: s.mood.clone(),
            options: choices(sound::MOODS.iter().copied()),
        },
        Widget::Text { text: "Mengganti susunan efek suara. Bisa diurungkan.".into() },
        Widget::Divider,
        Widget::Heading { text: "Saat memutar".into() },
        toggle("skip", "Lewati versi sped up, slowed, nightcore", s.skip),
        toggle("greet", "Tampilkan nama tiap lagu baru", s.greet),
        toggle("chorus", "Tandai reff di lirik", s.chorus),
        Widget::Button { id: "reset".into(), label: "Kembalikan bawaan".into() },
    ]
}

pub fn input(s: &mut Settings, id: &str, value: &str) -> Reply {
    let number = value.parse::<f32>().unwrap_or(0.0);
    let on = value == "true";
    let mut actions = Vec::new();
    match id {
        "palette" => s.palette = value.into(),
        "radius" => s.radius = number,
        "glass" => s.glass = number,
        "art" => s.art = number,
        "mood" => {
            s.mood = value.into();
            actions.push(Action::Audio { rack: sound::rack(value) });
        }
        "skip" => s.skip = on,
        "greet" => s.greet = on,
        "chorus" => s.chorus = on,
        "reset" => *s = Settings::default(),
        _ => {}
    }
    Reply { actions, panel: Some(draw(s)), vars: Some(theme::vars(s)), ..Reply::default() }
}
