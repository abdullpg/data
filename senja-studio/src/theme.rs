//! The palettes, as the CSS variables the stylesheets read.

use std::collections::BTreeMap;

use crate::Settings;

/// Id, name, accent, second colour, deep colour, ink on the accent.
pub const PALETTES: [(&str, &str, &str, &str, &str, &str); 4] = [
    ("senja", "Senja", "#f2a65a", "#c96f8f", "#4b3f72", "#2a1608"),
    ("laut", "Laut", "#5fb8c9", "#3f7fb5", "#1f3a5f", "#04222a"),
    ("hutan", "Hutan", "#8fbf7a", "#4f8a6e", "#23443a", "#0d2110"),
    ("malam", "Malam", "#b7a6f0", "#6f6bc4", "#221f47", "#161033"),
];

pub fn next(current: &str) -> &'static str {
    let at = PALETTES.iter().position(|p| p.0 == current).unwrap_or(0);
    PALETTES[(at + 1) % PALETTES.len()].0
}

pub fn vars(s: &Settings) -> BTreeMap<String, String> {
    let p = PALETTES.iter().find(|p| p.0 == s.palette).unwrap_or(&PALETTES[0]);
    [
        ("--primary", p.2.to_string()),
        ("--primary-foreground", p.5.to_string()),
        ("--accent", p.2.to_string()),
        ("--accent-foreground", p.5.to_string()),
        ("--ring", p.2.to_string()),
        ("--senja-a", p.2.to_string()),
        ("--senja-b", p.3.to_string()),
        ("--senja-c", p.4.to_string()),
        ("--radius", format!("{}px", s.radius.clamp(0.0, 24.0))),
        ("--senja-blur", format!("{}px", s.glass.clamp(0.0, 30.0))),
        ("--senja-art", format!("{}", s.art.clamp(0.0, 60.0) / 100.0)),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect()
}
