//! Press events only. The host supplies the board's keycodes in Key order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    PlayPause,
    NextTrack,
    PrevTrack,
    VoiceAssistant,
    Back,
    Home,
}

const KEYS: [Key; 6] = [
    Key::PlayPause,
    Key::NextTrack,
    Key::PrevTrack,
    Key::VoiceAssistant,
    Key::Back,
    Key::Home,
];

/// Linux input defaults. Override with measured panel codes if needed.
pub const DEFAULT_CODES: [u16; 6] = [164, 163, 165, 582, 158, 102];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// USB HID Consumer page (0x0c), usage ID.
    Consumer(u16),
    InvokeSiri,
    GoBack,
    GoHome,
}

impl Key {
    pub fn action(self) -> Action {
        match self {
            Self::PlayPause => Action::Consumer(0xcd),
            Self::NextTrack => Action::Consumer(0xb5),
            Self::PrevTrack => Action::Consumer(0xb6),
            Self::VoiceAssistant => Action::InvokeSiri,
            Self::Back => Action::GoBack,
            Self::Home => Action::GoHome,
        }
    }
}

pub struct Mapper {
    codes: [u16; 6],
    last: [Option<u64>; 6],
    debounce_ms: u64,
}

impl Mapper {
    pub fn new(codes: [u16; 6], debounce_ms: u64) -> Self {
        Self { codes, last: [None; 6], debounce_ms }
    }

    pub fn press(&mut self, code: u16, now_ms: u64) -> Option<Action> {
        let index = self.codes.iter().position(|&c| c == code)?;
        if let Some(last) = self.last[index] {
            if now_ms.checked_sub(last)? < self.debounce_ms {
                return None;
            }
        }
        self.last[index] = Some(now_ms);
        Some(KEYS[index].action())
    }
}

#[cfg(test)]
mod tests {
    use super::{Action::*, *};

    #[test]
    fn all_default_actions() {
        let mut m = Mapper::new(DEFAULT_CODES, 80);
        let actions = [Consumer(205), Consumer(181), Consumer(182), InvokeSiri, GoBack, GoHome];
        for (code, action) in DEFAULT_CODES.into_iter().zip(actions) {
            assert_eq!(m.press(code, 0), Some(action));
        }
    }

    #[test]
    fn independent_debounce_window() {
        let mut m = Mapper::new(DEFAULT_CODES, 80);
        assert_eq!(m.press(158, 1), Some(GoBack));
        assert_eq!(m.press(158, 80), None);
        assert_eq!(m.press(102, 80), Some(GoHome));
        assert_eq!(m.press(158, 81), Some(GoBack));
    }

    #[test]
    fn clock_rollback_does_not_reset_window() {
        let mut m = Mapper::new(DEFAULT_CODES, 10);
        assert_eq!(m.press(102, 100), Some(GoHome));
        assert_eq!(m.press(102, 0), None);
        assert_eq!(m.press(102, 110), Some(GoHome));
    }

    #[test]
    fn custom_codes_and_no_debounce() {
        let mut m = Mapper::new([1, 2, 3, 4, 5, 6], 0);
        assert_eq!(m.press(164, 0), None);
        assert_eq!(m.press(4, 0), Some(InvokeSiri));
        assert_eq!(m.press(4, 0), Some(InvokeSiri));
    }
}
