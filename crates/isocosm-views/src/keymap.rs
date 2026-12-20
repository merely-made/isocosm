use std::sync::LazyLock;

use isomere::{Binding, Keymap};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Press {
    Plain(String),
    Ctrl(String),
    Named(NamedPress),
}

impl Press {
    pub fn plain(key: &str) -> Self {
        Self::Plain(key.to_owned())
    }

    pub fn ctrl(key: &str) -> Self {
        Self::Ctrl(key.to_owned())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NamedPress {
    Enter,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardKey {
    Command,
    Whisper,
    Face,
    FogView,
    Focus,
    EndTurn,
    Undo,
    Redo,
    Pan(i8, i8),
}

const CRIB: [&str; 4] = ["arrows", "r", "enter", "f"];

pub static KEYMAP: LazyLock<Keymap<'static, Press, BoardKey>> = LazyLock::new(|| Keymap {
    separator: " / ",
    infix: ": ",
    bindings: vec![
        Binding::group(
            "arrows",
            "pan",
            vec![
                (Press::Named(NamedPress::ArrowLeft), BoardKey::Pan(-1, 1)),
                (Press::Named(NamedPress::ArrowRight), BoardKey::Pan(1, -1)),
                (Press::Named(NamedPress::ArrowUp), BoardKey::Pan(-1, -1)),
                (Press::Named(NamedPress::ArrowDown), BoardKey::Pan(1, 1)),
            ],
        ),
        Binding::one("r", "face", Press::plain("r"), BoardKey::Face),
        Binding::one(
            "enter",
            "end turn",
            Press::Named(NamedPress::Enter),
            BoardKey::EndTurn,
        ),
        Binding::one("f", "fog view", Press::plain("f"), BoardKey::FogView),
        Binding::one("c", "focus height", Press::plain("c"), BoardKey::Focus),
        Binding::one(">", "command line", Press::plain(">"), BoardKey::Command),
        Binding::one("w", "whisper", Press::plain("w"), BoardKey::Whisper),
        Binding::one("ctrl+z", "undo", Press::ctrl("z"), BoardKey::Undo),
        Binding::one("ctrl+y", "redo", Press::ctrl("y"), BoardKey::Redo),
    ],
});

pub fn key_hint() -> String {
    KEYMAP.help_where(|binding| CRIB.contains(&binding.keys))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_crib_is_the_sentence_the_panel_used_to_carry() {
        assert_eq!(
            key_hint(),
            "arrows: pan / r: face / enter: end turn / f: fog view"
        );
    }

    #[test]
    fn every_plain_verb_is_claimed_exactly_once() {
        for (press, want) in [
            (Press::plain(">"), BoardKey::Command),
            (Press::plain("w"), BoardKey::Whisper),
            (Press::plain("r"), BoardKey::Face),
            (Press::plain("f"), BoardKey::FogView),
            (Press::plain("c"), BoardKey::Focus),
            (Press::Named(NamedPress::Enter), BoardKey::EndTurn),
            (Press::ctrl("z"), BoardKey::Undo),
            (Press::ctrl("y"), BoardKey::Redo),
            (Press::Named(NamedPress::ArrowUp), BoardKey::Pan(-1, -1)),
        ] {
            assert_eq!(KEYMAP.command(&press), Some(&want), "{press:?}");
        }
        assert_eq!(KEYMAP.command(&Press::plain("z")), None);
        assert_eq!(
            KEYMAP.command(&Press::ctrl("r")),
            None,
            "a chord the declaration never claimed is not the plain key"
        );
        assert_eq!(KEYMAP.presses().count(), 12);
    }
}
