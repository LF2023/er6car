//! Signed 16-bit stereo. One call to mix_frame advances time by one sample pair.
pub const SAMPLE_RATE: u32 = 48_000;
pub const CHANNELS: usize = 2;
pub const FRAMES_PER_BLOCK: usize = 960;
pub type Frame = [i16; CHANNELS];
pub const UNITY: i32 = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Source {
    Media,
    Navigation,
    PhoneCall,
    Siri,
}

#[derive(Default)]
struct Ramp {
    start: i32,
    current: i32,
    target: i32,
    elapsed: u32,
}

impl Ramp {
    fn set(&mut self, target: i32, immediate: bool) {
        if immediate {
            self.current = target;
        }
        if immediate || target != self.target {
            self.start = self.current;
            self.target = target;
            self.elapsed = 0;
        }
    }

    fn tick(&mut self, frames: u32) -> i32 {
        if self.current != self.target {
            self.elapsed += 1;
            let delta = i64::from(self.target - self.start) * i64::from(self.elapsed);
            self.current = self.start + (delta / i64::from(frames)) as i32;
        }
        self.current
    }
}

pub struct Router {
    active: [bool; 4],
    media: Ramp,
    ramp_frames: u32,
}

impl Router {
    pub fn new(ramp_frames: u32) -> Self {
        Self {
            active: [false; 4],
            media: Ramp::default(),
            ramp_frames,
        }
    }

    pub fn focus(&self) -> Option<Source> {
        use Source::*;
        [PhoneCall, Siri, Navigation, Media]
            .into_iter()
            .find(|&s| self.active[s as usize])
    }

    pub fn set_active(&mut self, source: Source, active: bool) {
        use Source::*;
        let starting = source == Media && active && !self.active[Media as usize];
        self.active[source as usize] = active;
        let target = match self.focus() {
            _ if !self.active[Media as usize] => 0,
            Some(Navigation) => 3000,
            Some(Siri) => 1500,
            Some(Media) => UNITY,
            _ => 0,
        };
        // Calls and stopped streams must not leak even one media frame.
        self.media.set(target, starting || target == 0 || self.ramp_frames == 0);
    }

    /// Gain in ten-thousandths, after the most recently processed frame.
    pub fn media_gain(&self) -> i32 {
        self.media.current
    }

    /// Inputs indexed by Source discriminant: media, navigation, call, Siri.
    pub fn mix_frame(&mut self, inputs: [Frame; 4]) -> Frame {
        let gain = self.media.tick(self.ramp_frames);
        let foreground = match self.focus() {
            Some(Source::Media) | None => [0; 2],
            Some(s) => inputs[s as usize],
        };
        let mut out = [0; 2];
        for ch in 0..CHANNELS {
            let media = i32::from(inputs[Source::Media as usize][ch]) * gain / UNITY;
            out[ch] = (media + i32::from(foreground[ch]))
                .clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{Source::*, *};

    const INPUT: [Frame; 4] = [[10000, -10000], [10, -10], [42, 43], [30, 31]];

    #[test]
    fn inactive_sources_are_silent() {
        let mut r = Router::new(4);
        assert_eq!(r.mix_frame(INPUT), [0, 0]);
        r.set_active(Media, true);
        assert_eq!(r.mix_frame(INPUT), INPUT[0]);
        r.set_active(Media, false);
        assert_eq!(r.mix_frame(INPUT), [0, 0]);
    }

    #[test]
    fn linear_duck_and_restore() {
        let mut r = Router::new(4);
        r.set_active(Media, true);
        r.set_active(Navigation, true);
        for gain in [8250, 6500, 4750, 3000, 3000] {
            assert_eq!(r.mix_frame(INPUT), [gain + 10, -gain - 10]);
        }
        r.set_active(Navigation, false);
        for gain in [4750, 6500, 8250, 10000] {
            assert_eq!(r.mix_frame(INPUT), [gain, -gain]);
        }
    }

    #[test]
    fn retarget_from_current_gain() {
        let mut r = Router::new(2);
        r.set_active(Media, true);
        r.set_active(Navigation, true);
        r.mix_frame(INPUT);
        r.set_active(Siri, true);
        assert_eq!(r.mix_frame(INPUT), [4030, -3969]);
        assert_eq!(r.media_gain(), 4000);
    }

    #[test]
    fn call_preempts_immediately_and_restores_priority() {
        let mut r = Router::new(2);
        for s in [Media, Navigation, Siri, PhoneCall] {
            r.set_active(s, true);
        }
        assert_eq!(r.focus(), Some(PhoneCall));
        assert_eq!(r.mix_frame(INPUT), INPUT[2]);
        assert_eq!(r.media_gain(), 0);
        r.set_active(PhoneCall, false);
        assert_eq!(r.focus(), Some(Siri));
        assert_eq!(r.mix_frame(INPUT), [780, -719]);
        r.set_active(Siri, false);
        assert_eq!(r.focus(), Some(Navigation));
    }

    #[test]
    fn zero_ramp_saturates_both_channels() {
        let mut r = Router::new(0);
        r.set_active(Media, true);
        r.set_active(Navigation, true);
        let mut input = INPUT;
        input[1] = [i16::MAX, i16::MIN];
        assert_eq!(r.media_gain(), 3000);
        assert_eq!(r.mix_frame(input), input[1]);
    }

    #[test]
    fn full_block_reaches_target_exactly() {
        let mut r = Router::new(FRAMES_PER_BLOCK as u32);
        r.set_active(Media, true);
        r.set_active(Navigation, true);
        for _ in 0..FRAMES_PER_BLOCK {
            r.set_active(Navigation, true);
            r.mix_frame(INPUT);
        }
        assert_eq!(r.media_gain(), 3000);
    }
}
