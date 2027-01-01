use crate::protected_port;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlTransfer {
    pub request_type: u8,
    pub request: u8,
    pub value: u16,
    pub index: u16,
    pub length: u16,
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanError {
    ForbiddenTarget,
    TooManyStrings,
    InvalidString(usize),
    InvalidProtocol,
}

#[derive(Debug)]
pub struct UsbSwitchSequence {
    steps: Vec<ControlTransfer>,
}

impl UsbSwitchSequence {
    /// Strings are positional, starting at AOA index zero.
    pub fn new(
        vid: u16,
        port: &str,
        interface: Option<&str>,
        strings: &[&str],
    ) -> Result<Self, PlanError> {
        if vid != 0x12d1 || port.is_empty() || protected_port(port)
            || port == "usb0" || interface == Some("usb0")
        {
            return Err(PlanError::ForbiddenTarget);
        }
        if strings.len() > 6 {
            return Err(PlanError::TooManyStrings);
        }
        let mut steps = vec![ControlTransfer {
            request_type: 0xc0,
            request: 0x33,
            value: 0,
            index: 0,
            length: 2,
            payload: Vec::new(),
        }];
        for (index, s) in strings.iter().enumerate() {
            if s.is_empty() || s.len() >= 64 || s.contains('\0') {
                return Err(PlanError::InvalidString(index));
            }
            let mut payload = s.as_bytes().to_vec();
            payload.push(0);
            steps.push(ControlTransfer {
                request_type: 0x40,
                request: 0x34,
                value: 0,
                index: index as u16,
                length: payload.len() as u16,
                payload,
            });
        }
        steps.push(ControlTransfer {
            request_type: 0x40,
            request: 0x35,
            value: 0,
            index: 0,
            length: 0,
            payload: Vec::new(),
        });
        Ok(Self { steps })
    }

    pub fn get_protocol(&self) -> &ControlTransfer {
        &self.steps[0]
    }

    pub fn after_protocol(&self, reply: &[u8]) -> Result<&[ControlTransfer], PlanError> {
        let bytes: [u8; 2] = reply.try_into().map_err(|_| PlanError::InvalidProtocol)?;
        if u16::from_le_bytes(bytes) == 0 {
            return Err(PlanError::InvalidProtocol);
        }
        Ok(&self.steps[1..])
    }

    /// For display only. No protocol response has been received.
    pub fn preview(&self) -> &[ControlTransfer] {
        &self.steps
    }
}
