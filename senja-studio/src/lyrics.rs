//! Marks the lines that come back: a line sung three times or more is most likely the chorus.

use std::collections::HashMap;

fn key(line: &str) -> String {
    line.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

pub fn mark_chorus(lines: &[String]) -> Vec<String> {
    let mut times: HashMap<String, usize> = HashMap::new();
    for line in lines {
        *times.entry(key(line)).or_default() += 1;
    }
    lines
        .iter()
        .map(|line| {
            let k = key(line);
            // Short lines ("yeah", "oh") repeat without being a chorus.
            if k.len() >= 10 && times[&k] >= 3 { "↻ reff".to_string() } else { String::new() }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_line_sung_three_times_is_marked() {
        let lines: Vec<String> = ["Kembali ke rumah", "yeah", "yeah", "yeah", "kembali, ke rumah!", "Kembali ke rumah"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let notes = super::mark_chorus(&lines);
        assert_eq!(notes.iter().filter(|n| !n.is_empty()).count(), 3);
        assert!(notes[1].is_empty());
    }
}
