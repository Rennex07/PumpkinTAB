use std::{collections::BTreeMap, sync::Mutex};

use crate::{
    scoreboard::{OBJECTIVE, line_key},
    text,
};
use pumpkin_plugin_api::{
    player::Player,
    scoreboard::{BedrockDisplaySlot, BedrockSortOrder},
};

static TITLES: Mutex<BTreeMap<String, (String, String)>> = Mutex::new(BTreeMap::new());

/// Bedrock supports legacy codes, but not Java hex colors.
fn legacy(value: &str) -> String {
    let value = text::to_legacy(value);
    let mut out = String::new();
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '&' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('&') | None => out.push('&'),
            Some('x') => {
                for _ in 0..6 {
                    if chars.peek() == Some(&'&') {
                        chars.next();
                        chars.next();
                    }
                }
            }
            Some(code) => {
                out.push('\u{a7}');
                out.push(code);
            }
        }
    }
    out
}

pub fn clear(player: &Player) {
    let Some(client) = player.as_bedrock() else {
        return;
    };
    let key = pumpkin_plugin_api::uuid::to_string(player.get_id());
    TITLES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(&key);
    let board = client.get_scoreboard();
    if board.has_objective(OBJECTIVE) {
        board.remove_objective(OBJECTIVE);
    }
}

pub fn render(player: &Player, title: &str, lines: Vec<(usize, String, i32)>) {
    let Some(client) = player.as_bedrock() else {
        return;
    };
    let key = pumpkin_plugin_api::uuid::to_string(player.get_id());
    let world = player.get_world();
    let location = format!("{}/{}", world.get_name(), world.get_dimension());
    let title = legacy(title);
    let previous = TITLES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(key, (location.clone(), title.clone()));
    let board = client.get_scoreboard();
    let exists = board.has_objective(OBJECTIVE);
    let changed_world = previous.as_ref().is_some_and(|(old, _)| old != &location);
    if changed_world && exists {
        board.remove_objective(OBJECTIVE);
    }
    if !exists || changed_world {
        board.add_objective(OBJECTIVE, &title, BedrockSortOrder::Descending);
        board.set_display_slot(BedrockDisplaySlot::Sidebar, OBJECTIVE);
    } else if previous.as_ref().is_none_or(|(_, old)| old != &title) {
        board.update_objective(OBJECTIVE, &title, BedrockSortOrder::Descending);
    }
    let wanted: BTreeMap<String, i32> = lines
        .into_iter()
        .map(|(index, text, score)| (format!("{}{}", line_key(index), legacy(&text)), score))
        .collect();
    let current: BTreeMap<String, i32> =
        board.get_objective_scores(OBJECTIVE).into_iter().collect();
    for name in current.keys() {
        if !wanted.contains_key(name) {
            board.remove_score(name, OBJECTIVE);
        }
    }
    for (name, score) in wanted {
        if current.get(&name) != Some(&score) {
            board.update_score(&name, OBJECTIVE, score);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bedrock_legacy_uses_section_codes_and_preserves_ampersands() {
        assert_eq!(legacy("&aGreen & text"), "\u{a7}aGreen & text");
        assert_eq!(legacy("&#ff0000Red"), "Red");
    }
}
