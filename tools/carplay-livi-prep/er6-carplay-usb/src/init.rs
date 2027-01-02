//! Pure initialization plan. No USB transfers or persistent settings changes.

use crate::protocol::{Frame, BOX_SETTINGS, OPEN};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub format: u32,
    pub packet_max: u32,
    pub ibox_version: u32,
    pub phone_work_mode: u32,
}

pub const ER6: Settings = Settings {
    width: 960,
    height: 1280,
    fps: 30,
    format: 5,
    packet_max: 49152,
    ibox_version: 2,
    phone_work_mode: 2,
};

impl Settings {
    pub fn build_init(self) -> [Frame; 2] {
        let words = [
            self.width,
            self.height,
            self.fps,
            self.format,
            self.packet_max,
            self.ibox_version,
            self.phone_work_mode,
        ];
        let open = words.into_iter().flat_map(u32::to_le_bytes).collect();
        // Proposed BoxSettings schema, pending hardware verification.
        let settings = format!(
            concat!(
                "{{\"width\":{},\"height\":{},\"fps\":{},\"format\":{},",
                "\"packet_max\":{},\"iBoxVersion\":{},\"phoneWorkMode\":{}}}"
            ),
            self.width, self.height, self.fps, self.format, self.packet_max,
            self.ibox_version, self.phone_work_mode
        );
        [
            Frame { msg_type: OPEN, payload: open },
            Frame { msg_type: BOX_SETTINGS, payload: settings.into_bytes() },
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::FrameDecoder;

    #[test]
    fn portrait_open_exact_bytes() {
        let [open, _] = ER6.build_init();
        assert_eq!(open.msg_type, 1);
        assert_eq!(open.payload, vec![
            0xc0, 3, 0, 0, 0, 5, 0, 0, 30, 0, 0, 0, 5, 0, 0, 0,
            0, 0xc0, 0, 0, 2, 0, 0, 0, 2, 0, 0, 0,
        ]);
    }

    #[test]
    fn settings_json_is_stable() {
        let [_, settings] = ER6.build_init();
        assert_eq!(settings.msg_type, 0x19);
        assert_eq!(settings.payload.as_slice(),
            br#"{"width":960,"height":1280,"fps":30,"format":5,"packet_max":49152,"iBoxVersion":2,"phoneWorkMode":2}"#);
    }

    #[test]
    fn both_messages_follow_input() {
        let [open, settings] = Settings { fps: 24, ..ER6 }.build_init();
        assert_eq!(&open.payload[8..12], &24_u32.to_le_bytes());
        assert!(String::from_utf8(settings.payload).unwrap().contains("\"fps\":24"));
    }

    #[test]
    fn init_round_trip() {
        let plan = ER6.build_init();
        let bytes: Vec<u8> = plan.iter().flat_map(|frame| frame.encode().unwrap()).collect();
        let mut decoder = FrameDecoder::new();
        assert_eq!(decoder.feed(&bytes).unwrap(), plan.to_vec());
        decoder.finish().unwrap();
    }
}
