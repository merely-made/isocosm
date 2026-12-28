use cambium_genet_winit_host::{Key, NamedKey};
use mesocosm_runtime::{Named, Press, continuation::LoopAnswer};

pub const VIEW_KEY: &str = "y";

pub fn lower(key: &Key) -> Option<Press> {
    Some(match key {
        Key::Named(named) => Press::Named(match named {
            NamedKey::Space => Named::Space,
            NamedKey::Enter => Named::Enter,
            NamedKey::Tab => Named::Tab,
            NamedKey::Escape => Named::Escape,
            NamedKey::ArrowUp => Named::ArrowUp,
            NamedKey::ArrowDown => Named::ArrowDown,
            NamedKey::ArrowLeft => Named::ArrowLeft,
            NamedKey::ArrowRight => Named::ArrowRight,
            _ => return None,
        }),
        Key::Character(c) => {
            let mut chars = c.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => Press::char(c),
                _ => return None,
            }
        },
        _ => return None,
    })
}

pub fn board_cursor(key: &Key) -> bool { matches!(key, Key::Named(NamedKey::Tab)) }

pub fn round_key(key: &Key) -> Option<LoopAnswer> {
    let Key::Character(c) = key else { return None };
    Some(match c.to_lowercase().as_str() {
        "d" => LoopAnswer::Call,
        "a" => LoopAnswer::Extend,
        "h" => LoopAnswer::Forfeit,
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevKey {
    TogglePause,
    Step,
    StepN,
    SlowDown,
    SpeedUp,
    FollowNext,
    FollowBack,
    FollowSelf,
    EndEpoch,
    ForceBirth,
    Kill,
    PlaceMatter,
}

impl DevKey {
    pub fn changes_the_world(self) -> bool {
        matches!(
            self,
            Self::EndEpoch | Self::ForceBirth | Self::Kill | Self::PlaceMatter
        )
    }
}

pub fn dev_key(key: &Key) -> Option<DevKey> {
    let Key::Character(c) = key else { return None };
    Some(match c.to_lowercase().as_str() {
        "p" => DevKey::TogglePause,
        "." => DevKey::Step,
        "," => DevKey::StepN,
        "[" => DevKey::SlowDown,
        "]" => DevKey::SpeedUp,
        "n" => DevKey::FollowNext,
        "b" => DevKey::FollowBack,
        "m" => DevKey::FollowSelf,
        "x" => DevKey::EndEpoch,
        "f" => DevKey::ForceBirth,
        "k" => DevKey::Kill,
        "g" => DevKey::PlaceMatter,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_lower_once_and_lowercase() {
        assert_eq!(lower(&Key::Character("E".into())), Some(Press::Char('e')));
        assert_eq!(lower(&Key::Named(NamedKey::Space)), Some(Press::Named(Named::Space)));
        assert_eq!(lower(&Key::Named(NamedKey::PageUp)), None);
    }

    #[test]
    fn round_keys_answer_and_collide_with_nothing() {
        for (key, answer) in [("d", LoopAnswer::Call), ("A", LoopAnswer::Extend), ("h", LoopAnswer::Forfeit)] {
            assert_eq!(round_key(&Key::Character(key.into())), Some(answer), "{key}");
            assert_eq!(dev_key(&Key::Character(key.into())), None, "{key}");
        }
        for key in ["e", "q", "s", "t", "r", "w", "n", "z", "x"] {
            assert_eq!(round_key(&Key::Character(key.into())), None, "{key}");
        }
        assert_eq!(round_key(&Key::Named(NamedKey::Enter)), None);
    }

    #[test]
    fn the_holding_keys_are_free_of_round_and_dev_keys() {
        for key in ["1", "2", "3", "4", "9", "0"] {
            assert_eq!((round_key(&Key::Character(key.into())), dev_key(&Key::Character(key.into()))), (None, None), "{key}");
        }
    }

    #[test]
    fn dev_keys_never_collide_with_play_keys() {
        for key in ["e", "q", "s", "t", "r"] {
            assert_eq!(dev_key(&Key::Character(key.into())), None, "{key}");
        }
        assert!(!board_cursor(&Key::Named(NamedKey::Enter)));
    }
}
