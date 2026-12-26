//! Sound moods, as the app's own effects. The app clamps every number, keeps its safety limiter
//! and keeps a headphone correction where it is.

use serde_json::{json, Value};

pub const MOODS: [(&str, &str); 5] =
    [("asli", "Asli"), ("hangat", "Hangat"), ("jernih", "Jernih"), ("lapang", "Lapang"), ("malam", "Malam")];

fn module(kind: &str, params: Value) -> Value {
    json!({ "on": true, "kind": kind, "params": params })
}

pub fn rack(mood: &str) -> Value {
    let modules = match mood {
        "hangat" => vec![
            module("bass", json!({ "gain": 3.5 })),
            module("treble", json!({ "gain": -1.5 })),
        ],
        "jernih" => vec![
            module("treble", json!({ "gain": 3.0 })),
            module("bass", json!({ "gain": -1.0 })),
        ],
        "lapang" => vec![
            module("stereo", json!({ "width": 1.35 })),
            module("crossfeed", json!({})),
        ],
        // Quiet parts up, loud parts held down, for listening late.
        "malam" => vec![
            module("compressor", json!({ "threshold": -24.0, "ratio": 3.0, "makeup": 4.0 })),
            module("treble", json!({ "gain": -2.0 })),
        ],
        _ => Vec::new(),
    };
    json!({ "modules": modules })
}
