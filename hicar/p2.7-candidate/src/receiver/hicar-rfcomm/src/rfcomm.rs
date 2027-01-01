//! RFCOMM session state machines (TS 07.10 multiplexing in user space).
//!
//! Two roles, mirroring the author's ER6 bridge (`linux-platform-er6.pl`):
//!
//! * [`ServerSession`] — inbound multiplexer (the phone is the RFCOMM
//!   initiator, we are the responder). One L2CAP PSM 3 connection carries a
//!   *multiplexer*: DLCI 0 plus any number of data link connections (DLCs),
//!   each identified by its DLCI (`server_channel << 1 | 1` for DLCs opened by
//!   the initiator). Handles SABM/UA/DISC/DM, PN (DLC parameter negotiation),
//!   MSC, RPN/NSC/Test/FCon echoes, and delivers/accepts UIH data per DLC.
//!   Outbound data is credit-gated per DLC and capped by the MTU negotiated in
//!   the peer's PN (initial credits = PN credits; a PN with 0 credits blocks TX
//!   until the peer grants credits with a UIH P/F frame, as TS 07.10 requires).
//!   Incoming data frames consume the credits we granted in our PN response;
//!   when fewer than 5 remain and credit-based flow control was negotiated we
//!   grant 15 more.
//!
//! * [`ClientMux`] — outbound multiplexer: the car initiates ONE L2CAP PSM 3
//!   connection to the phone and opens any number of DLCs on it (DLCI =
//!   channel * 2 for channels we open). Startup: SABM(0) -> UA(0), then per
//!   DLC: PN command -> PN response -> SABM(DLCI) -> UA(DLCI) -> MSC command.
//!   Multiple DLCs (e.g. Nearby control and business) share that single L2CAP
//!   connection so the phone never sees a second multiplexer per peer.
//!   Outbound data is credit-gated only when credit-based flow control is
//!   negotiated (CBFC_I / CBFC_R), capped by the peer's MTU (<= 120-byte
//!   chunks). Receive credits are replenished in bulk when they drop below
//!   RX_REPLENISH_BELOW; basic TS 07.10 mode exchanges no credit bytes.
//!
//! Every received frame must pass structural validation and the FCS check
//! (2-octet scope for UIH, 3-octet scope for commands, per `ts0710`); frames
//! that fail are dropped and counted.
//!
//! Transport is abstracted: callers feed received L2CAP bytes via `feed()`
//! and write the returned frames to the L2CAP socket. No kernel RFCOMM needed.

use crate::ts0710::{self, Frame, Kind};
use std::collections::BTreeMap;

/// Initial credits granted to the peer in a PN response and on replenishment.
pub const GRANTED_CREDITS: u8 = 15;
/// Replenish when fewer than this many receive credits remain.
const RX_REPLENISH_BELOW: u8 = 5;
const CHUNK: usize = 120;
/// Drop the receive buffer if a malformed peer stops frame parsing.
const RX_LIMIT: usize = 65536;

/// Thin wrapper so tests and session code share one MCC construction path.
fn mcc_frame(cr_addr: bool, is_cmd: bool, mtype: u8, data: &[u8]) -> Vec<u8> {
    ts0710::mcc(cr_addr, is_cmd, mtype, data)
}

/// PN negotiation variants (from the Perl bridge's `@PN_VARIANTS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PnVariant {
    pub name: &'static str,
    /// C/R bit of the DLCI-0 address octet on our PN response.
    pub a: bool,
    /// MCC C/R bit on our PN response (1 = command, 0 = response).
    pub m: bool,
    /// Include the peer's DLCI in the PN response (else 0).
    pub d: bool,
    /// Override MTU (0 = use the peer's MTU).
    pub mtu: u16,
}

pub const PN_VARIANTS: [PnVariant; 7] = [
    PnVariant { name: "A1M1D1", a: true, m: true, d: true, mtu: 0 },
    PnVariant { name: "A0M0D1", a: false, m: false, d: true, mtu: 0 },
    PnVariant { name: "A1M0D1", a: true, m: false, d: true, mtu: 0 },
    PnVariant { name: "A0M1D1", a: false, m: true, d: true, mtu: 0 },
    PnVariant { name: "A1M1D0", a: true, m: true, d: false, mtu: 0 },
    PnVariant { name: "A0M0D0", a: false, m: false, d: false, mtu: 0 },
    PnVariant { name: "A1M1D1M666", a: true, m: true, d: true, mtu: 666 },
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// Payload data for the peer application on `dlci`.
    Data { dlci: u8, data: Vec<u8> },
    /// The data link `dlci` became established.
    Established { dlci: u8 },
    /// Peer closed `dlci` (or the multiplexer when `dlci == 0`).
    Closed { dlci: u8 },
}

/// Parsed multiplexer control message (UIH on DLCI 0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mcc {
    pub mtype: u8,
    pub is_cmd: bool,
    pub data: Vec<u8>,
}

/// Decode an MCC payload (`mo, len8, data...`).
pub fn parse_mcc(body: &[u8]) -> Option<Mcc> {
    if body.len() < 2 {
        return None;
    }
    let mo = body[0];
    let mtype = (mo >> 2) & 0x3f;
    let is_cmd = mo & 0x02 != 0;
    let n = (body[1] >> 1) as usize;
    if body.len() < 2 + n {
        return None;
    }
    Some(Mcc {
        mtype,
        is_cmd,
        data: body[2..2 + n].to_vec(),
    })
}

/// PN payload fields (DLC parameter negotiation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pn {
    pub dlci: u8,
    pub flow: u8,
    pub ack: u8,
    pub mtu: u16,
    pub credits: u8,
}

pub fn parse_pn(md: &[u8]) -> Option<Pn> {
    if md.len() < 2 {
        return None;
    }
    Some(Pn {
        dlci: md[0],
        flow: md[1] & 0xf0,
        ack: if md.len() >= 4 { md[3] } else { 0 },
        mtu: if md.len() >= 6 {
            u16::from_le_bytes([md[4], md[5]])
        } else {
            666
        },
        credits: if md.len() >= 8 { md[7] } else { 0 },
    })
}

/// Encode a PN payload: `dlci, flow, 0, ack, mtu(le16), 0, credits`.
pub fn pn_payload(dlci: u8, flow: u8, ack: u8, mtu: u16, credits: u8) -> Vec<u8> {
    let mut v = vec![dlci, flow, 0, ack];
    v.extend_from_slice(&mtu.to_le_bytes());
    v.push(0);
    v.push(credits);
    v
}

// ---------------------------------------------------------------------------
// Server (acceptor / responder) session with multiple DLCs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Dlc {
    established: bool,
    mtu: u16,
    tx_credits: u32,
    flow_on: bool,
    pending_tx: Vec<u8>,
    rx_credits_left: u8,
    /// True when the peer's PN requested/confirmed credit-based flow control
    /// (convergence layer CBFC). In basic TS 07.10 mode data is not gated by
    /// credits and no credit bytes are exchanged.
    credit_mode: bool,
}

impl Dlc {
    fn new() -> Self {
        Dlc { established: false, mtu: 666, tx_credits: 0, flow_on: false, pending_tx: Vec::new(), rx_credits_left: 0, credit_mode: false }
    }
}

/// Maximum number of trace lines retained for `take_trace()`.
const TRACE_LIMIT: usize = 512;

fn push_trace(s: &mut ServerSession, line: String) {
    if s.trace.len() >= TRACE_LIMIT {
        s.trace.drain(..TRACE_LIMIT / 2);
    }
    s.trace.push(line);
}

fn flush_server(s: &mut ServerSession, out: &mut Vec<Vec<u8>>) {
    let cap = s.chunk;
    let mut notes: Vec<String> = Vec::new();
    for (dlci, dlc) in s.dlcs.iter_mut() {
        if !dlc.established {
            continue;
        }
        // TS 07.10 credit-based flow control: one frame per credit, and no
        // frame larger than the MTU negotiated in the peer's PN. In basic
        // TS 07.10 mode (no CBFC convergence layer) send without credits.
        let chunk = cap.min(dlc.mtu.max(1) as usize);
        while !dlc.pending_tx.is_empty() && (!dlc.credit_mode || dlc.tx_credits > 0) {
            let n = dlc.pending_tx.len().min(chunk);
            let part: Vec<u8> = dlc.pending_tx.drain(..n).collect();
            if dlc.credit_mode {
                dlc.tx_credits -= 1;
            }
            notes.push(format!(
                "tx UIH dlci={} len={} credit=none credit_mode={} tx_credits_left={} pending_left={}",
                dlci, n, dlc.credit_mode, dlc.tx_credits, dlc.pending_tx.len()
            ));
            out.push(ts0710::uih(*dlci, false, &part, None));
        }
    }
    for n in notes {
        push_trace(s, n);
    }
}

/// Inbound RFCOMM multiplexer (phone initiates; we are the acceptor).
#[derive(Debug)]
pub struct ServerSession {
    rx: Vec<u8>,
    dlcs: BTreeMap<u8, Dlc>,
    closed: bool,
    variant: PnVariant,
    chunk: usize,
    bad_frames: u64,
    trace: Vec<String>,
}

impl Default for ServerSession {
    fn default() -> Self {
        Self::new()
    }
}

impl ServerSession {
    pub fn new() -> Self {
        ServerSession {
            rx: Vec::new(),
            dlcs: BTreeMap::new(),
            closed: false,
            variant: PN_VARIANTS[0],
            chunk: CHUNK,
            bad_frames: 0,
            trace: Vec::new(),
        }
    }

    /// Drain concise, payload-free frame/credit trace lines for diagnostics.
    pub fn take_trace(&mut self) -> Vec<String> {
        std::mem::take(&mut self.trace)
    }

    pub fn set_variant(&mut self, v: PnVariant) {
        self.variant = v;
    }
    pub fn is_closed(&self) -> bool {
        self.closed
    }
    /// Frames dropped because of a bad FCS or invalid structure.
    pub fn bad_frames(&self) -> u64 {
        self.bad_frames
    }
    pub fn is_established(&self, dlci: u8) -> bool {
        self.dlcs.get(&dlci).is_some_and(|d| d.established)
    }
    pub fn active_dlcis(&self) -> Vec<u8> {
        self.dlcs.iter().filter(|(_, d)| d.established).map(|(k, _)| *k).collect()
    }
    pub fn tx_credits(&self, dlci: u8) -> Option<u32> {
        self.dlcs.get(&dlci).map(|d| d.tx_credits)
    }

    /// Bytes currently buffered per DLC waiting for credits/UA.
    pub fn pending_tx_len(&self, dlci: u8) -> usize {
        self.dlcs.get(&dlci).map(|d| d.pending_tx.len()).unwrap_or(0)
    }
    pub fn rx_credits_left(&self, dlci: u8) -> Option<u8> {
        self.dlcs.get(&dlci).map(|d| d.rx_credits_left)
    }

    /// Feed received L2CAP bytes. Returns frames to send and application events.
    pub fn feed(&mut self, bytes: &[u8]) -> (Vec<Vec<u8>>, Vec<Event>) {
        let mut out = Vec::new();
        let mut events = Vec::new();
        if self.closed {
            return (out, events);
        }
        self.rx.extend_from_slice(bytes);
        let frames = ts0710::parse_all(&mut self.rx);
        if self.rx.len() > RX_LIMIT {
            // Unterminated garbage: drop it rather than growing without bound.
            self.rx.clear();
            self.bad_frames += 1;
        }
        for f in frames {
            push_trace(
                self,
                format!(
                    "rx {:?} dlci={} cr={} pf={} len={} credit={:?} accepted={}",
                    f.kind, f.dlci(), f.cr(), f.p_or_f, f.payload.len(), f.credit, f.accepted()
                ),
            );
            if !f.accepted() {
                self.bad_frames += 1;
                continue;
            }
            self.handle_frame(&f, &mut out, &mut events);
            flush_server(self, &mut out);
            if self.closed {
                break;
            }
        }
        (out, events)
    }

    fn handle_frame(&mut self, f: &Frame, out: &mut Vec<Vec<u8>>, events: &mut Vec<Event>) {
        let d = f.dlci();
        let mut notes: Vec<String> = Vec::new();
        match f.kind {
            Kind::Sabm => {
                out.push(ts0710::ua_reply(f.address));
                if d != 0 {
                    let fresh = match self.dlcs.get_mut(&d) {
                        Some(dlc) => {
                            let fresh = !dlc.established;
                            dlc.established = true;
                            fresh
                        }
                        None => {
                            let mut dlc = Dlc::new();
                            dlc.established = true;
                            self.dlcs.insert(d, dlc);
                            true
                        }
                    };
                    if fresh {
                        events.push(Event::Established { dlci: d });
                        // MSC command with encoded DLC address byte + 0x8d (DV/RTR).
                        out.push(mcc_frame(false, true, 0x38, &[f.address, 0x8d]));
                    }
                }
            }
            Kind::Dm => {
                if d == 0 {
                    self.closed = true;
                    events.push(Event::Closed { dlci: 0 });
                } else if self.dlcs.remove(&d).is_some() {
                    events.push(Event::Closed { dlci: d });
                }
            }
            Kind::Ua => {}
            Kind::Disc => {
                out.push(ts0710::ua_reply(f.address));
                if d == 0 {
                    self.closed = true;
                    events.push(Event::Closed { dlci: 0 });
                } else if self.dlcs.remove(&d).is_some() {
                    events.push(Event::Closed { dlci: d });
                }
            }
            Kind::Uih => {
                if d == 0 {
                    if let Some(mcc) = parse_mcc(&f.payload) {
                        self.handle_mcc(&mcc, out);
                    }
                } else if let Some(dlc) = self.dlcs.get_mut(&d) {
                    // A credit byte grants us transmit credits in CBFC mode.
                    if dlc.credit_mode {
                        if let Some(c) = f.credit {
                            dlc.tx_credits = dlc.tx_credits.saturating_add(c as u32);
                        }
                    }
                    if !f.payload.is_empty() && dlc.established {
                        if dlc.credit_mode && dlc.rx_credits_left > 0 {
                            dlc.rx_credits_left -= 1;
                        }
                        events.push(Event::Data { dlci: d, data: f.payload.clone() });
                        if dlc.credit_mode && dlc.flow_on && dlc.rx_credits_left < RX_REPLENISH_BELOW {
                            out.push(ts0710::uih(d, false, &[], Some(GRANTED_CREDITS)));
                            dlc.rx_credits_left = dlc.rx_credits_left.saturating_add(GRANTED_CREDITS);
                            notes.push(format!(
                                "tx credit dlci={} credit={} rx_credits_left={}",
                                d, GRANTED_CREDITS, dlc.rx_credits_left
                            ));
                        }
                    }
                }
            }
            Kind::Other(_) => {}
        }
        for n in notes {
            push_trace(self, n);
        }
    }

    fn handle_mcc(&mut self, m: &Mcc, out: &mut Vec<Vec<u8>>) {
        let mut notes: Vec<String> = Vec::new();
        match m.mtype {
            0x20 => {
                // PN
                if let Some(pn) = parse_pn(&m.data) {
                    let d = pn.dlci;
                    if d != 0 {
                        let v = self.variant;
                        let credit_mode = matches!(pn.flow, 0xf0 | 0xe0);
                        let note;
                        {
                            let dlc = self.dlcs.entry(d).or_insert_with(Dlc::new);
                            if pn.mtu > 32 && pn.mtu < 1013 {
                                dlc.mtu = pn.mtu;
                            }
                            if m.is_cmd {
                                dlc.credit_mode = credit_mode;
                                dlc.tx_credits = if credit_mode { pn.credits as u32 } else { 0 };
                            } else if dlc.credit_mode {
                                // A PN response grants additional transmit credits.
                                dlc.tx_credits = dlc.tx_credits.saturating_add(pn.credits as u32);
                            }
                            dlc.flow_on = credit_mode;
                            note = format!(
                                "pn {} dlci={} cl=0x{:02x} mtu={} k={} credit_mode={} tx_credits={}",
                                if m.is_cmd { "cmd" } else { "rsp" }, d, pn.flow, pn.mtu, pn.credits,
                                dlc.credit_mode, dlc.tx_credits
                            );
                            if m.is_cmd {
                                let dfield = if v.d { pn.dlci } else { 0 };
                                let rmtu = if v.mtu != 0 {
                                    v.mtu
                                } else if pn.mtu != 0 {
                                    pn.mtu
                                } else {
                                    666
                                };
                                // TS 07.10 §5.5.3: a responder answers CBFC_I (15)
                                // with CBFC_R (14) and anything else with 0. Android
                                // only enables credit flow control when the PN
                                // response carries CBFC_R (0xE0); echoing 0xF0 made
                                // it fall back to basic TS 07.10 (no credit renewal).
                                let rcl = if credit_mode { 0xe0 } else { 0x00 };
                                let rk = if credit_mode { GRANTED_CREDITS } else { 0 };
                                let payload = pn_payload(dfield, rcl, pn.ack, rmtu, rk);
                                out.push(mcc_frame(v.a, false, 0x20, &payload));
                                dlc.rx_credits_left = rk;
                                notes.push(format!("{} => rsp cl=0x{:02x} mtu={} k={}", note, rcl, rmtu, rk));
                            } else {
                                notes.push(note);
                            }
                        }
                    }
                }
            }
            0x38 => {
                // MSC: echo commands as responses.
                if m.is_cmd {
                    out.push(mcc_frame(self.variant.a, false, 0x38, &m.data));
                }
            }
            0x24 | 0x04 | 0x08 | 0x28 | 0x18 => {
                // RPN / NSC / Test / FCON (0x28) / FCOFF (0x18; mtype = (mo >> 2) & 0x3f)
                if m.is_cmd {
                    out.push(mcc_frame(self.variant.a, false, m.mtype, &m.data));
                }
            }
            _ => {}
        }
        for n in notes {
            push_trace(self, n);
        }
    }

    /// Close one DLC from our side: drop its state and return the DISC frame
    /// to send (responder command: C/R=0, P=1).
    pub fn close_dlc(&mut self, dlci: u8) -> Vec<Vec<u8>> {
        self.dlcs.remove(&dlci);
        vec![ts0710::disc(dlci, false)]
    }

    /// Queue application data for `dlci`; returns frames to send (empty while
    /// that DLCI is not established yet — data stays buffered per DLCI).
    pub fn send(&mut self, dlci: u8, data: &[u8]) -> Vec<Vec<u8>> {
        let mut note = None;
        if let Some(dlc) = self.dlcs.get_mut(&dlci) {
            dlc.pending_tx.extend_from_slice(data);
            note = Some(format!(
                "queue dlci={} bytes={} pending={} established={} credit_mode={} tx_credits={}",
                dlci, data.len(), dlc.pending_tx.len(), dlc.established, dlc.credit_mode, dlc.tx_credits
            ));
        }
        if let Some(n) = note {
            push_trace(self, n);
        }
        let mut out = Vec::new();
        flush_server(self, &mut out);
        out
    }
}

// ---------------------------------------------------------------------------
// Client (initiator) multiplexer: one outbound L2CAP connection, many DLCs
// ---------------------------------------------------------------------------

/// Convergence layer values for PN negotiation (TS 07.10 §5.5.3, AOSP rfcdefs.h).
pub const PN_CL_BASIC: u8 = 0x00;
pub const PN_CL_CBFC_R: u8 = 0xe0;
pub const PN_CL_CBFC_I: u8 = 0xf0;

fn is_cbfc(flow: u8) -> bool {
    matches!(flow, PN_CL_CBFC_I | PN_CL_CBFC_R)
}

fn ua_resp(dlci: u8) -> Vec<u8> {
    // UA is a response: C/R = !is_initiator = 0 for us (mux initiator).
    ts0710::encode(ts0710::address(false, dlci), ts0710::UA | ts0710::PF_BIT, None, &[])
}

fn sabm_cmd(dlci: u8) -> Vec<u8> {
    ts0710::sabm(dlci, true)
}

fn disc_cmd(dlci: u8) -> Vec<u8> {
    ts0710::disc(dlci, true)
}

/// Why the multiplexer closed (DLCI 0 or L2CAP failure). Terminates all DLCs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MuxCloseReason {
    /// Peer sent DISC on DLCI 0.
    Disc,
    /// Peer sent DM on DLCI 0 (rejected or aborted multiplexer).
    Dm,
    /// Local close (shutdown / cleanup).
    LocalClose,
}

/// Why one DLC closed, while the multiplexer itself stays available.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DlcCloseReason {
    /// Peer refused or aborted this DLC with DM.
    Dm,
    /// Peer sent DISC for this DLC.
    Disc,
    /// Local close of this DLC.
    LocalClose,
    /// The multiplexer went down; carries the mux-level cause.
    Mux(MuxCloseReason),
}

/// Events from an outbound [`ClientMux`]. Close events carry concrete reasons
/// so callers never collapse protocol failures into a bare boolean.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientEvent {
    Established { dlci: u8 },
    Data { dlci: u8, data: Vec<u8> },
    DlcClosed { dlci: u8, reason: DlcCloseReason, stage: &'static str },
    MuxClosed { reason: MuxCloseReason },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DlcPhase {
    /// Waiting for mux UA(0) before sending PN.
    Queued,
    /// PN command sent, waiting for PN response.
    PnWait,
    /// PN response received and SABM(dlci) sent, waiting for UA(dlci).
    SabmWait,
    /// Incoming PN command received (we answered), waiting for peer SABM(dlci).
    PeerPnDone,
    /// DLC established (UA received for our SABM, or SABM received from peer).
    Established,
}

#[derive(Debug, Clone)]
struct ClientDlc {
    phase: DlcPhase,
    peer_mtu: u16,
    credit_mode: bool,
    /// Send credits granted to us by the peer (`pn.credits` of PN rsp or PN cmd).
    tx_credits: u32,
    /// Receive credits we granted the peer (`k` of our PN cmd / PN rsp).
    rx_credits_left: u32,
    msc_cmd_sent: bool,
    pending_tx: Vec<u8>,
}

impl ClientDlc {
    fn new(phase: DlcPhase) -> Self {
        ClientDlc {
            phase,
            peer_mtu: 666,
            credit_mode: false,
            tx_credits: 0,
            rx_credits_left: GRANTED_CREDITS as u32,
            msc_cmd_sent: false,
            pending_tx: Vec::new(),
        }
    }
}

/// Outbound RFCOMM multiplexer (car initiates L2CAP PSM 3 to phone and runs
/// TS 07.10 client role across multiple DLCs on that single L2CAP channel).
///
/// Address C/R rules (verified against AOSP `RFCOMM_CR(is_initiator, is_command)`
/// in `rfc_ts_frames.cc` and Linux `net/bluetooth/rfcomm/core.c`):
/// * SABM / DISC commands sent by mux initiator: `C/R = 1`.
/// * UA / DM responses sent by mux initiator: `C/R = 0`.
/// * **All UIH frames** (MCC commands, MCC responses, data, credit-only) sent by
///   mux initiator have outer address `C/R = 1`. MCC command/response lives in
///   the `mo` byte (`cr_m`), never in the outer UIH C/R.
/// * Initiator-opened DLCIs use `channel << 1` (even). Peer-opened DLCIs arriving
///   via SABM use odd DLCI (`(scn << 1) + 1`) on the same mux (AOSP `port_api.cc`).
#[derive(Debug)]
pub struct ClientMux {
    rx: Vec<u8>,
    mux_ok: bool,
    closed: bool,
    close_reason: Option<MuxCloseReason>,
    dlcs: BTreeMap<u8, ClientDlc>,
    /// Mux-level FCOFF/FCOFF throttle: when true, no DLC data UIH is emitted.
    tx_throttled: bool,
    credit_mode: bool,
    chunk: usize,
    bad_frames: u64,
    trace: Vec<String>,
}

impl Default for ClientMux {
    fn default() -> Self {
        Self::new()
    }
}

impl ClientMux {
    pub fn new() -> Self {
        ClientMux {
            rx: Vec::new(),
            mux_ok: false,
            closed: false,
            close_reason: None,
            dlcs: BTreeMap::new(),
            tx_throttled: false,
            credit_mode: false,
            chunk: CHUNK,
            bad_frames: 0,
            trace: Vec::new(),
        }
    }

    fn trace_push(&mut self, line: String) {
        if self.trace.len() >= TRACE_LIMIT {
            self.trace.drain(..TRACE_LIMIT / 2);
        }
        self.trace.push(line);
    }

    pub fn take_trace(&mut self) -> Vec<String> {
        std::mem::take(&mut self.trace)
    }

    /// Every UIH/MCC frame we emit has outer address C/R = 1 (mux initiator).
    fn mcc_tx(mtype: u8, is_cmd: bool, data: &[u8]) -> Vec<u8> {
        mcc_frame(true, is_cmd, mtype, data)
    }

    fn pn_cmd(dlci: u8) -> Vec<u8> {
        // Request CBFC_I (0xF0) and grant the peer GRANTED_CREDITS to send to us.
        Self::mcc_tx(0x20, true, &pn_payload(dlci, PN_CL_CBFC_I, 0, 666, GRANTED_CREDITS))
    }

    fn msc_cmd(dlci: u8) -> Vec<u8> {
        // MSC command: DLC address octet (C/R=1 per AOSP rfc_send_msc and Linux
        // rfcomm_send_msc `msc->dlci = __addr(1, dlci)`) + 0x8d (DV/RTR signals).
        Self::mcc_tx(0x38, true, &[ts0710::address(true, dlci), 0x8d])
    }

    /// First frame on a new outbound L2CAP connection: SABM(0) with P=1.
    pub fn startup(&self) -> Vec<Vec<u8>> {
        vec![sabm_cmd(0)]
    }

    pub fn is_mux_ok(&self) -> bool {
        self.mux_ok
    }

    pub fn is_closed(&self) -> bool {
        self.closed
    }

    pub fn close_reason(&self) -> Option<&MuxCloseReason> {
        self.close_reason.as_ref()
    }

    pub fn bad_frames(&self) -> u64 {
        self.bad_frames
    }

    pub fn credit_mode(&self) -> bool {
        self.credit_mode
    }

    pub fn is_established(&self, dlci: u8) -> bool {
        self.dlcs.get(&dlci).is_some_and(|d| d.phase == DlcPhase::Established)
    }

    /// Non-empty trace tail for stage diagnostics (payload-free by construction).
    pub fn trace_snapshot(&self) -> &[String] {
        &self.trace
    }

    pub fn active_dlcis(&self) -> Vec<u8> {
        self.dlcs.iter().filter(|(_, d)| d.phase == DlcPhase::Established).map(|(k, _)| *k).collect()
    }

    pub fn has_dlc(&self, dlci: u8) -> bool {
        self.dlcs.contains_key(&dlci)
    }

    /// Current handshake stage tag of `dlci` for precise timeout diagnostics.
    pub fn dlci_stage(&self, dlci: u8) -> Option<&'static str> {
        self.dlcs.get(&dlci).map(|d| match d.phase {
            DlcPhase::Queued => "mux_ua",
            DlcPhase::PnWait => "pn_rsp",
            DlcPhase::SabmWait => "dlc_ua",
            DlcPhase::PeerPnDone => "peer_sabm",
            DlcPhase::Established => "established",
        })
    }

    pub fn tx_credits(&self, dlci: u8) -> Option<u32> {
        self.dlcs.get(&dlci).map(|d| d.tx_credits)
    }

    /// Bytes currently buffered per DLC waiting for credits/UA.
    pub fn pending_tx_len(&self, dlci: u8) -> usize {
        self.dlcs.get(&dlci).map(|d| d.pending_tx.len()).unwrap_or(0)
    }

    pub fn rx_credits_left(&self, dlci: u8) -> Option<u32> {
        self.dlcs.get(&dlci).map(|d| d.rx_credits_left)
    }

    pub fn dlci_credit_mode(&self, dlci: u8) -> Option<bool> {
        self.dlcs.get(&dlci).map(|d| d.credit_mode)
    }

    pub fn peer_mtu(&self, dlci: u8) -> Option<u16> {
        self.dlcs.get(&dlci).map(|d| d.peer_mtu)
    }

    /// DLCI for an outgoing RFCOMM channel (1..=30): `channel << 1`.
    pub fn dlci_for_channel(channel: u8) -> u8 {
        (channel << 1) & 0x3f
    }

    /// Open `dlci` on this multiplexer. Returns frames to write immediately.
    ///
    /// * mux already established -> emits PN command now; otherwise PN is queued
    ///   until UA(0) arrives. Never sends SABM(dlci) before the PN response.
    /// * idempotent for a `dlci` that is already opening or established.
    pub fn open_dlci(&mut self, dlci: u8) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        if self.closed || !(2..=61).contains(&dlci) || dlci == 0 {
            return out;
        }
        if self.dlcs.contains_key(&dlci) {
            return out;
        }
        let phase = if self.mux_ok { DlcPhase::PnWait } else { DlcPhase::Queued };
        self.dlcs.insert(dlci, ClientDlc::new(phase));
        if self.mux_ok {
            out.push(Self::pn_cmd(dlci));
            self.trace_push(format!("open dlci={dlci} -> PN cmd (mux already up)"));
        } else {
            self.trace_push(format!("open dlci={dlci} queued until mux UA(0)"));
        }
        out
    }

    /// Queue application bytes for `dlci`; returns frames allowed to be sent now.
    pub fn send(&mut self, dlci: u8, data: &[u8]) -> Vec<Vec<u8>> {
        if self.closed || data.is_empty() {
            return Vec::new();
        }
        if let Some(d) = self.dlcs.get_mut(&dlci) {
            // Buffer bytes queued before UA(dlci) and emit once Established,
            // matching ServerSession::send (never drop early backend writes).
            d.pending_tx.extend_from_slice(data);
        }
        self.flush_dlc(dlci)
    }

    fn flush_dlc(&mut self, dlci: u8) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        if self.closed || self.tx_throttled {
            return out;
        }
        let chunk_cap = self.chunk;
        if let Some(d) = self.dlcs.get_mut(&dlci) {
            if d.phase != DlcPhase::Established {
                return out;
            }
            let chunk = chunk_cap.min(d.peer_mtu.clamp(23, 1013) as usize);
            while !d.pending_tx.is_empty() && (!d.credit_mode || d.tx_credits > 0) {
                let n = d.pending_tx.len().min(chunk);
                let part: Vec<u8> = d.pending_tx.drain(..n).collect();
                if d.credit_mode {
                    d.tx_credits -= 1;
                }
                // Data UIH: P/F=0, no credit octet (AOSP rfc_send_buf_uih and
                // Linux rfcomm_make_uih both set ctrl=0xEF for user data).
                out.push(ts0710::uih(dlci, true, &part, None));
            }
        }
        out
    }

    fn flush_all(&mut self) -> Vec<Vec<u8>> {
        let keys: Vec<u8> = self.dlcs.keys().copied().collect();
        let mut out = Vec::new();
        for dlci in keys {
            out.extend(self.flush_dlc(dlci));
        }
        out
    }

    /// Close one DLC locally without touching the rest of the multiplexer.
    pub fn close_dlc(&mut self, dlci: u8) -> Vec<Vec<u8>> {
        if dlci == 0 {
            return self.close_mux();
        }
        self.dlcs.remove(&dlci);
        vec![disc_cmd(dlci)]
    }

    /// Close the whole multiplexer locally (DISC on DLCI 0).
    pub fn close_mux(&mut self) -> Vec<Vec<u8>> {
        if self.closed {
            return Vec::new();
        }
        self.closed = true;
        self.close_reason = Some(MuxCloseReason::LocalClose);
        self.dlcs.clear();
        vec![disc_cmd(0)]
    }

    fn close_whole_mux(&mut self, reason: MuxCloseReason, events: &mut Vec<ClientEvent>) {
        if self.closed {
            return;
        }
        self.closed = true;
        self.close_reason = Some(reason.clone());
        let dlcs: Vec<u8> = self.dlcs.keys().copied().collect();
        self.dlcs.clear();
        for dlci in dlcs {
            events.push(ClientEvent::DlcClosed { dlci, reason: DlcCloseReason::Mux(reason.clone()), stage: "mux" });
        }
        events.push(ClientEvent::MuxClosed { reason });
    }

    fn close_one_dlc(&mut self, dlci: u8, reason: DlcCloseReason, events: &mut Vec<ClientEvent>) {
        if let Some(dlc) = self.dlcs.remove(&dlci) {
            let stage = match dlc.phase {
                DlcPhase::Queued | DlcPhase::PnWait => "pn_rsp",
                DlcPhase::SabmWait => "dlc_ua",
                DlcPhase::PeerPnDone => "peer_sabm",
                DlcPhase::Established => "established",
            };
            events.push(ClientEvent::DlcClosed { dlci, reason, stage });
        }
    }

    pub fn feed(&mut self, bytes: &[u8]) -> (Vec<Vec<u8>>, Vec<ClientEvent>) {
        let mut out = Vec::new();
        let mut events = Vec::new();
        if self.closed {
            return (out, events);
        }
        self.rx.extend_from_slice(bytes);
        let frames = ts0710::parse_all(&mut self.rx);
        if self.rx.len() > RX_LIMIT {
            self.rx.clear();
            self.bad_frames += 1;
            self.trace_push("rx buffer limit exceeded; dropping unparseable bytes".into());
        }
        for f in frames {
            if !f.accepted() {
                self.bad_frames += 1;
                self.trace_push(format!("drop invalid frame kind={:?} dlci={} len={}", f.kind, f.dlci(), f.payload.len()));
                continue;
            }
            self.handle_frame(&f, &mut out, &mut events);
            out.extend(self.flush_all());
            if self.closed {
                break;
            }
        }
        (out, events)
    }

    fn handle_frame(&mut self, f: &Frame, out: &mut Vec<Vec<u8>>, events: &mut Vec<ClientEvent>) {
        let d = f.dlci();
        match f.kind {
            Kind::Ua => {
                if d == 0 {
                    if !self.mux_ok {
                        self.mux_ok = true;
                        self.trace_push("mux UA(0) received -> send queued PN commands".into());
                        let pending: Vec<u8> = self
                            .dlcs
                            .iter()
                            .filter(|(_, v)| v.phase == DlcPhase::Queued)
                            .map(|(k, _)| *k)
                            .collect();
                        for dlci in pending {
                            if let Some(v) = self.dlcs.get_mut(&dlci) {
                                v.phase = DlcPhase::PnWait;
                            }
                            out.push(Self::pn_cmd(dlci));
                        }
                    }
                    return;
                }
                if let Some(dlc) = self.dlcs.get_mut(&d) {
                    if dlc.phase == DlcPhase::SabmWait {
                        dlc.phase = DlcPhase::Established;
                        if !dlc.msc_cmd_sent {
                            dlc.msc_cmd_sent = true;
                            out.push(Self::msc_cmd(d));
                        }
                        self.trace_push(format!("DLC established dlci={d}"));
                        events.push(ClientEvent::Established { dlci: d });
                    }
                }
            }
            Kind::Sabm => {
                if d == 0 {
                    // Simultaneous mux open collision: respond UA(0) and treat
                    // the multiplexer as established, then send queued PNs.
                    out.push(ua_resp(0));
                    if !self.mux_ok {
                        self.mux_ok = true;
                        let pending: Vec<u8> = self
                            .dlcs
                            .iter()
                            .filter(|(_, v)| v.phase == DlcPhase::Queued)
                            .map(|(k, _)| *k)
                            .collect();
                        for dlci in pending {
                            if let Some(v) = self.dlcs.get_mut(&dlci) {
                                v.phase = DlcPhase::PnWait;
                            }
                            out.push(Self::pn_cmd(dlci));
                        }
                    }
                    return;
                }
                if !self.mux_ok {
                    self.trace_push(format!("ignoring SABM dlci={d} before mux UA(0)"));
                    return;
                }
                out.push(ua_resp(d));
                // SABM retransmission for an already established DLC: only UA.
                if self.is_established(d) {
                    return;
                }
                let mut dlc = self.dlcs.remove(&d).unwrap_or_else(|| ClientDlc::new(DlcPhase::Established));
                // Only an established outgoing DLC whose UA was delayed shouldn't
                // be overwritten here; for Incoming / PeerPnDone / SabmWait:
                // SABM from peer completes the DLC establishment.
                dlc.phase = DlcPhase::Established;
                let need_msc = !dlc.msc_cmd_sent;
                dlc.msc_cmd_sent = true;
                self.dlcs.insert(d, dlc);
                if need_msc {
                    out.push(Self::msc_cmd(d));
                }
                self.trace_push(format!("peer SABM dlci={d} -> UA + MSC, Established"));
                events.push(ClientEvent::Established { dlci: d });
            }
            Kind::Disc => {
                out.push(ua_resp(d));
                if d == 0 {
                    self.close_whole_mux(MuxCloseReason::Disc, events);
                } else {
                    self.close_one_dlc(d, DlcCloseReason::Disc, events);
                    self.trace_push(format!("peer DISC dlci={d}: DLC closed, mux kept alive"));
                }
            }
            Kind::Dm => {
                if d == 0 {
                    self.close_whole_mux(MuxCloseReason::Dm, events);
                } else {
                    self.close_one_dlc(d, DlcCloseReason::Dm, events);
                    self.trace_push(format!("peer DM dlci={d}: DLC rejected/closed, mux kept alive"));
                }
            }
            Kind::Uih => {
                if d == 0 {
                    if let Some(mcc) = parse_mcc(&f.payload) {
                        self.handle_mcc(&mcc, out);
                    } else {
                        self.bad_frames += 1;
                    }
                } else if let Some(dlc) = self.dlcs.get_mut(&d) {
                    if dlc.credit_mode {
                        if let Some(c) = f.credit {
                            dlc.tx_credits = dlc.tx_credits.saturating_add(c as u32);
                        }
                    }
                    if !f.payload.is_empty() && dlc.phase == DlcPhase::Established {
                        if dlc.credit_mode {
                            dlc.rx_credits_left = dlc.rx_credits_left.saturating_sub(1);
                            if dlc.rx_credits_left < RX_REPLENISH_BELOW as u32 {
                                let grant = (GRANTED_CREDITS as u32).saturating_sub(dlc.rx_credits_left).max(1) as u8;
                                dlc.rx_credits_left = dlc.rx_credits_left.saturating_add(grant as u32);
                                // Credit-only UIH: P/F=1, length 0, credit octet,
                                // outer address C/R = 1 (initiator).
                                out.push(ts0710::uih(d, true, &[], Some(grant)));
                            }
                        }
                        events.push(ClientEvent::Data { dlci: d, data: f.payload.clone() });
                    }
                } else {
                    // Unknown DLC UIH: ignore; never tear down the mux over it.
                    self.trace_push(format!("ignoring UIH data for unknown dlci={d}"));
                }
            }
            Kind::Other(_) => {}
        }
    }

    fn handle_mcc(&mut self, m: &Mcc, out: &mut Vec<Vec<u8>>) {
        match m.mtype {
            0x20 => {
                // PN (DLC parameter negotiation).
                let Some(pn) = parse_pn(&m.data) else {
                    return;
                };
                let d = pn.dlci;
                if d == 0 {
                    return;
                }
                let mtu_ok = (23..=1013).contains(&pn.mtu);
                if m.is_cmd {
                    // Peer-initiated PN command: answer with PN response. Per
                    // AOSP `port_get_credits(p_port, k)` on ParNegInd, peer's
                    // `pn.credits` grants US credits to send to peer (`tx_credits`).
                    let cm = is_cbfc(pn.flow);
                    self.credit_mode |= cm;
                    let rcl = if cm { PN_CL_CBFC_R } else { PN_CL_BASIC };
                    let rk = if cm { GRANTED_CREDITS } else { 0 };
                    let rmtu = if mtu_ok { pn.mtu } else { 666 };
                    out.push(Self::mcc_tx(0x20, false, &pn_payload(d, rcl, pn.ack, rmtu, rk)));

                    // Record parameters. A peer PN command for an outgoing DLC
                    // we are already opening must not overwrite its PnWait /
                    // Established phase (otherwise its PN response is ignored).
                    let was_existing = self.dlcs.contains_key(&d);
                    let mut entry = self.dlcs.remove(&d).unwrap_or_else(|| ClientDlc::new(DlcPhase::PeerPnDone));
                    if !was_existing {
                        entry.phase = DlcPhase::PeerPnDone;
                    }
                    if mtu_ok {
                        entry.peer_mtu = pn.mtu;
                    }
                    entry.credit_mode = cm;
                    entry.tx_credits = if cm { pn.credits as u32 } else { 0 };
                    entry.rx_credits_left = rk as u32;
                    self.dlcs.insert(d, entry);
                    self.trace_push(format!("peer PN cmd dlci={d} cl=0x{:02x} k={} -> PN rsp", pn.flow, pn.credits));
                } else {
                    // PN response to our PN command.
                    let Some(dlc) = self.dlcs.get_mut(&d) else {
                        self.trace_push(format!("ignore PN rsp for unrequested dlci={d}"));
                        return;
                    };
                    if dlc.phase != DlcPhase::PnWait {
                        self.trace_push(format!("ignore duplicate/stale PN rsp for dlci={d}"));
                        return;
                    }
                    dlc.phase = DlcPhase::SabmWait;
                    let cm = is_cbfc(pn.flow);
                    self.credit_mode |= cm;
                    dlc.credit_mode = cm;
                    // PN response `k` REPLACES initial send credits (never += a
                    // second initial grant). UIH credit frames add later.
                    dlc.tx_credits = if cm { pn.credits as u32 } else { 0 };
                    if mtu_ok {
                        dlc.peer_mtu = pn.mtu;
                    }
                    let mtu_log = dlc.peer_mtu;
                    out.push(sabm_cmd(d));
                    self.trace_push(format!("PN rsp dlci={d} credit_mode={cm} k={} mtu={mtu_log} -> SABM", pn.credits));
                }
            }
            0x38 => {
                // MSC command -> MSC response (`cr_m = false`, outer UIH C/R = 1).
                if m.is_cmd {
                    out.push(Self::mcc_tx(0x38, false, &m.data));
                }
            }
            0x08 => {
                // Test command -> Test response with identical data.
                if m.is_cmd {
                    out.push(Self::mcc_tx(0x08, false, &m.data));
                }
            }
            0x18 | 0x28 => {
                // FCOFF (0x18) / FCON (0x28). `mtype` is `(mo >> 2) & 0x3f`, so
                // these are 0x18 and 0x28 (not 0x60/0xa0 which can never match).
                if m.is_cmd {
                    self.tx_throttled = m.mtype == 0x18;
                    out.push(Self::mcc_tx(m.mtype, false, &[]));
                    self.trace_push(format!("{} mux -> tx_throttled={}", if self.tx_throttled { "FCOFF" } else { "FCON" }, self.tx_throttled));
                    if !self.tx_throttled {
                        let mut more = self.flush_all();
                        // Note: handle_mcc runs inside feed loop which flushes after
                        // return, so frames queued here flush in the same batch.
                        out.append(&mut more);
                    }
                }
            }
            0x24 | 0x04 => {
                // RPN / NSC commands -> matching response.
                if m.is_cmd {
                    out.push(Self::mcc_tx(m.mtype, false, &m.data));
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

fn phone_pn(dlci: u8, flow: u8, credits: u8) -> Vec<u8> {
        phone_pn_mtu(dlci, flow, credits, 666)
    }

fn phone_pn_mtu(dlci: u8, flow: u8, credits: u8, mtu: u16) -> Vec<u8> {
        mcc_frame(false, true, 0x20, &pn_payload(dlci, flow, 0, mtu, credits))
    }

fn established_server(channel: u8) -> (ServerSession, u8) {
        let mut server = ServerSession::new();
        let dlci = (channel << 1) | 1; // DLC opened by the initiator (phone)
        let _ = server.feed(&phone_pn(dlci, 0xf0, GRANTED_CREDITS));
        let (_, ev) = server.feed(&ts0710::sabm(dlci, true));
        assert_eq!(ev, vec![Event::Established { dlci }]);
        (server, dlci)
    }

    fn phone_pn_rsp(dlci: u8, flow: u8, credits: u8, mtu: u16) -> Vec<u8> {
        // Mux acceptor (phone) replies on DLCI 0 UIH with outer C/R = 0 (not
        // initiator) and MCC cr_m = 0 (response).
        mcc_frame(false, false, 0x20, &pn_payload(dlci, flow, 0, mtu, credits))
    }

    fn phone_ua(dlci: u8) -> Vec<u8> {
        // Acceptor sending UA response: C/R = !peer_is_initiator = 1.
        ts0710::ua_reply(ts0710::address(true, dlci))
    }

    fn establish_mux_with(specs: &[(u8, u8, u8, u16)]) -> (ClientMux, Vec<Vec<u8>>) {
        let mut client = ClientMux::new();
        let mut out = client.startup();
        for &(ch, _, _, _) in specs {
            out.extend(client.open_dlci(ClientMux::dlci_for_channel(ch)));
        }
        assert_eq!(out.len(), 1, "only SABM(0) before mux UA");
        let (o, ev) = client.feed(&ts0710::ua_reply(0x03));
        assert!(ev.is_empty());
        assert_eq!(o.len(), specs.len(), "one PN command per queued DLC after UA(0)");
        out.extend(o);
        for &(ch, flow, credits, mtu) in specs {
            let dlci = ClientMux::dlci_for_channel(ch);
            let (o, ev) = client.feed(&phone_pn_rsp(dlci, flow, credits, mtu));
            assert!(ev.is_empty());
            assert_eq!(o.len(), 1, "SABM only after PN response");
            let sabm = ts0710::parse_one(&o[0]).unwrap();
            assert_eq!(sabm.kind, Kind::Sabm);
            assert!(sabm.cr(), "SABM from initiator has C/R=1");
            assert_eq!(sabm.dlci(), dlci);
            let (o, ev) = client.feed(&phone_ua(dlci));
            assert_eq!(ev, vec![ClientEvent::Established { dlci }]);
            assert!(o.iter().any(|f| parse_mcc(&ts0710::parse_one(f).unwrap().payload).is_some_and(|m| m.mtype == 0x38 && m.is_cmd)));
            out.extend(o);
        }
        assert!(client.is_mux_ok());
        (client, out)
    }

    fn established_client(channel: u8) -> ClientMux {
        establish_mux_with(&[(channel, PN_CL_CBFC_R, GRANTED_CREDITS, 666)]).0
    }


    #[test]
    fn mcc_roundtrip() {
        let m = mcc_frame(true, true, 0x38, &[0x0b, 0x8d]);
        let f = ts0710::parse_one(&m).unwrap();
        assert!(f.accepted());
        let mcc = parse_mcc(&f.payload).unwrap();
        assert_eq!(mcc.mtype, 0x38);
        assert!(mcc.is_cmd);
        assert_eq!(mcc.data, vec![0x0b, 0x8d]);
    }

    #[test]
    fn pn_payload_layout() {
        let p = pn_payload(4, 0xf0, 0, 666, 15);
        assert_eq!(p.len(), 8);
        assert_eq!(p[0], 4);
        assert_eq!(p[1], 0xf0);
        assert_eq!(u16::from_le_bytes([p[4], p[5]]), 666);
        assert_eq!(p[7], 15);
        let pn = parse_pn(&p).unwrap();
        assert_eq!(pn.dlci, 4);
        assert_eq!(pn.mtu, 666);
        assert_eq!(pn.credits, 15);
    }

    #[test]
    fn server_answers_pn_and_msc() {
        let mut server = ServerSession::new();
        // Phone sends PN command for dlci 4 with k=0, mtu 666.
        let pn_cmd = phone_pn(4, 0xf0, GRANTED_CREDITS);
        let (o, _) = server.feed(&pn_cmd);
        assert_eq!(o.len(), 1);
        let f = ts0710::parse_one(&o[0]).unwrap();
        assert!(f.accepted());
        let m = parse_mcc(&f.payload).unwrap();
        assert_eq!(m.mtype, 0x20);
        assert!(!m.is_cmd); // response
        let pn = parse_pn(&m.data).unwrap();
        assert_eq!(pn.dlci, 4);
        assert_eq!(pn.credits, 15);
        // TS 07.10 §5.5.3 / AOSP PORT_ParNegCnf: the responder must answer
        // CBFC_I (0xF0) with CBFC_R (0xE0); echoing 0xF0 drops Android to
        // basic TS 07.10 and silently kills credit renewal.
        assert_eq!(pn.flow, 0xe0);
        assert!(!server.is_established(4));

        // Phone sends SABM on dlci 4 -> UA + MSC command, Established.
        let sabm = ts0710::sabm(4, true);
        let (o, ev) = server.feed(&sabm);
        assert_eq!(ev, vec![Event::Established { dlci: 4 }]);
        assert_eq!(o.len(), 2);
        let ua = ts0710::parse_one(&o[0]).unwrap();
        assert_eq!(ua.kind, Kind::Ua);
        assert!(ua.accepted());
        let msc = ts0710::parse_one(&o[1]).unwrap();
        assert!(msc.accepted());
        let mm = parse_mcc(&msc.payload).unwrap();
        assert_eq!(mm.mtype, 0x38);
        assert!(mm.is_cmd);
        assert_eq!(mm.data, vec![0x13, 0x8d]); // addr(4, cr=1)=0x13 + 0x8d

        // Phone sends MSC command -> server echoes as response.
        let msc_cmd = mcc_frame(false, true, 0x38, &[0x13, 0x8d]);
        let (o, _) = server.feed(&msc_cmd);
        assert_eq!(o.len(), 1);
        let f = ts0710::parse_one(&o[0]).unwrap();
        assert!(f.accepted());
        let m = parse_mcc(&f.payload).unwrap();
        assert_eq!(m.mtype, 0x38);
        assert!(!m.is_cmd);
        assert_eq!(m.data, vec![0x13, 0x8d]);
    }

    #[test]
    fn server_chunks_outbound_and_buffers_until_established() {
        let mut server = ServerSession::new();
        // Before any PN/SABM, send to an unknown dlci emits nothing.
        assert!(server.send(4, b"early").is_empty());
        // PN cmd creates the DLC (not established yet): send buffers.
        let pn_cmd = phone_pn(4, 0xf0, GRANTED_CREDITS);
        let _ = server.feed(&pn_cmd);
        assert!(server.send(4, b"early").is_empty());
        let (o, ev) = server.feed(&ts0710::sabm(4, true));
        assert_eq!(ev, vec![Event::Established { dlci: 4 }]);
        // o = UA + MSC cmd + flushed UIH("early")
        assert_eq!(o.len(), 3);
        let uih = ts0710::parse_one(&o[2]).unwrap();
        assert!(uih.accepted());
        assert_eq!(uih.kind, Kind::Uih);
        assert_eq!(uih.dlci(), 4);
        assert!(!uih.cr());
        assert_eq!(uih.payload, b"early");

        // Large payload chunks into 120-byte UIH frames.
        let big = vec![0x42u8; 250];
        let out = server.send(4, &big);
        assert_eq!(out.len(), 3);
        let sizes: Vec<usize> = out
            .iter()
            .map(|b| {
                let f = ts0710::parse_one(b).unwrap();
                assert!(f.accepted());
                f.payload.len()
            })
            .collect();
        assert_eq!(sizes, vec![120, 120, 10]);
    }

    #[test]
    fn server_ts710_pn_answers_zero_convergence_and_does_not_gate_tx() {
        let mut server = ServerSession::new();
        let (o, _) = server.feed(&phone_pn(4, 0x00, 0));
        assert_eq!(o.len(), 1);
        let f = ts0710::parse_one(&o[0]).unwrap();
        let m = parse_mcc(&f.payload).unwrap();
        let pn = parse_pn(&m.data).unwrap();
        assert_eq!(pn.flow, 0x00, "TS 07.10 request (cl=0) is answered with cl=0");
        assert_eq!(pn.credits, 0);
        let (_, ev) = server.feed(&ts0710::sabm(4, true));
        assert_eq!(ev, vec![Event::Established { dlci: 4 }]);
        // Basic TS 07.10: no credit budget, all pending data flows immediately
        // (still split at the 120-byte chunk limit).
        let out = server.send(4, &vec![0x55u8; 200]);
        assert_eq!(out.len(), 2, "120 + 80 bytes without waiting for credits");
        let sizes: Vec<usize> = out.iter().map(|b| ts0710::parse_one(b).unwrap().payload.len()).collect();
        assert_eq!(sizes, vec![120, 80]);
        for b in &out {
            let f = ts0710::parse_one(b).unwrap();
            assert!(f.accepted());
            assert_eq!(f.credit, None);
        }
        // No credit replenishment frames in basic mode: 20 inbound frames
        // produce no outbound credit UIH.
        let mut replies = Vec::new();
        for _ in 0..20 {
            let (o, _) = server.feed(&ts0710::uih(4, true, b"x", None));
            replies.extend(o);
        }
        assert!(replies.is_empty(), "unexpected credit frame in TS 07.10 mode: {replies:?}");
    }

    #[test]
    fn server_credit_replenishes_before_budget_runs_out_and_trace_is_payload_free() {
        let mut server = ServerSession::new();
        let (o, _) = server.feed(&phone_pn(4, 0xf0, 2));
        assert_eq!(o.len(), 1);
        let (_, _) = server.feed(&ts0710::sabm(4, true));
        // Only 2 credits: a 300-byte payload yields 2 frames (240 bytes) now,
        // the rest waits for a credit frame from the peer.
        let out = server.send(4, &[b'S'; 300]);
        assert_eq!(out.len(), 2);
        assert_eq!(server.tx_credits(4), Some(0));
        let (o, _) = server.feed(&ts0710::uih(4, true, b"", Some(5)));
        assert_eq!(o.len(), 1);
        let f = ts0710::parse_one(&o[0]).unwrap();
        assert_eq!(f.payload.len(), 60);
        // Sending 11 inbound data frames drives rx_credits_left from 15 to 4,
        // which must emit one replenishment UIH with credit 15.
        let mut replenished = Vec::new();
        for _ in 0..11 {
            let (o, _) = server.feed(&ts0710::uih(4, true, b"d", None));
            replenished.extend(o);
        }
        assert_eq!(replenished.len(), 1);
        let r = ts0710::parse_one(&replenished[0]).unwrap();
        assert!(r.accepted() && r.p_or_f);
        assert_eq!(r.credit, Some(15));
        let trace = server.take_trace();
        assert!(trace.iter().any(|l| l.contains("pn cmd dlci=4 cl=0xf0") && l.contains("rsp cl=0xe0")));
        assert!(trace.iter().any(|l| l.starts_with("tx credit dlci=4 credit=15")));
        assert!(trace.iter().any(|l| l.starts_with("rx Uih dlci=4")));
        // Trace lines never contain payload bytes.
        assert!(!trace.iter().any(|l| l.contains("SSSS")));
    }

    #[test]
    fn server_dlci_zero_sabm_and_disc_manage_the_multiplexer() {
        let mut server = ServerSession::new();
        let (o, ev) = server.feed(&ts0710::sabm(0, true));
        assert_eq!(o, vec![ts0710::ua_reply(0x03)]);
        assert!(ev.is_empty());
        assert!(!server.is_closed());
        let (o, ev) = server.feed(&ts0710::disc(0, true));
        assert_eq!(o, vec![ts0710::ua_reply(0x03)]);
        assert_eq!(ev, vec![Event::Closed { dlci: 0 }]);
        assert!(server.is_closed());
    }

    #[test]
    fn server_multiple_dlcis_on_one_connection_are_isolated() {
        let mut server = ServerSession::new();
        // Phone opens two DLCs over one multiplexer (e.g. HiCar control + business).
        let dlci_a = (2u8 << 1) | 1; // channel 2 -> dlci 5
        let dlci_b = (3u8 << 1) | 1; // channel 3 -> dlci 7
        let pn_a = phone_pn(dlci_a, 0xf0, GRANTED_CREDITS);
        let pn_b = phone_pn(dlci_b, 0xf0, GRANTED_CREDITS);
        let mut out = Vec::new();
        let (o, ev) = server.feed(&pn_a);
        out.extend(o);
        assert!(ev.is_empty());
        let (o, ev) = server.feed(&pn_b);
        out.extend(o);
        assert!(ev.is_empty());
        assert_eq!(out.len(), 2, "two PN responses");
        for r in &out {
            let f = ts0710::parse_one(r).unwrap();
            assert!(f.accepted());
            assert_eq!(f.dlci(), 0);
        }
        // Establish A then B (and a repeated SABM for A is idempotent).
        let (o, ev) = server.feed(&ts0710::sabm(dlci_a, true));
        assert_eq!(ev, vec![Event::Established { dlci: dlci_a }]);
        assert_eq!(o.len(), 2); // UA + MSC cmd
        let (o, ev) = server.feed(&ts0710::sabm(dlci_b, true));
        assert_eq!(ev, vec![Event::Established { dlci: dlci_b }]);
        assert_eq!(o.len(), 2);
        let (o, ev) = server.feed(&ts0710::sabm(dlci_a, true));
        assert_eq!(o.len(), 1, "repeated SABM only gets UA");
        assert!(ev.is_empty());
        assert_eq!(server.active_dlcis(), vec![dlci_a, dlci_b]);

        // Data for each DLCI is isolated.
        let (o, ev) = server.feed(&ts0710::uih(dlci_a, true, b"aaa", None));
        assert!(o.is_empty());
        assert_eq!(ev, vec![Event::Data { dlci: dlci_a, data: b"aaa".to_vec() }]);
        let (_, ev) = server.feed(&ts0710::uih(dlci_b, true, b"bbb", None));
        assert_eq!(ev, vec![Event::Data { dlci: dlci_b, data: b"bbb".to_vec() }]);
        // Data for an unknown DLCI is ignored (not delivered to another DLC).
        let (o, ev) = server.feed(&ts0710::uih(9, true, b"zzz", None));
        assert!(o.is_empty() && ev.is_empty());

        // Outbound data goes to the right DLCI with the responder C/R bit (0).
        let out_a = server.send(dlci_a, b"to-a");
        let out_b = server.send(dlci_b, b"to-b");
        assert_eq!(out_a.len(), 1);
        assert_eq!(out_b.len(), 1);
        let fa = ts0710::parse_one(&out_a[0]).unwrap();
        let fb = ts0710::parse_one(&out_b[0]).unwrap();
        assert!(fa.accepted() && fb.accepted());
        assert_eq!((fa.dlci(), fa.cr(), fa.payload.as_slice()), (dlci_a, false, &b"to-a"[..]));
        assert_eq!((fb.dlci(), fb.cr(), fb.payload.as_slice()), (dlci_b, false, &b"to-b"[..]));

        // Closing one DLC does not close the other.
        let (o, ev) = server.feed(&ts0710::disc(dlci_a, true));
        assert_eq!(o, vec![ts0710::ua_reply(ts0710::address(true, dlci_a))]);
        assert_eq!(ev, vec![Event::Closed { dlci: dlci_a }]);
        assert!(!server.is_established(dlci_a));
        assert!(server.is_established(dlci_b));
        assert!(!server.is_closed());
        let (_, ev) = server.feed(&ts0710::uih(dlci_b, true, b"still", None));
        assert_eq!(ev, vec![Event::Data { dlci: dlci_b, data: b"still".to_vec() }]);
        // DM removes the remaining DLC too.
        let (_, ev) = server.feed(&ts0710::dm_reply(ts0710::address(true, dlci_b)));
        assert_eq!(ev, vec![Event::Closed { dlci: dlci_b }]);
        assert!(server.active_dlcis().is_empty());
        // Data after close is ignored.
        let (_, ev) = server.feed(&ts0710::uih(dlci_b, true, b"late", None));
        assert!(ev.is_empty());
    }

    #[test]
    fn server_replenishes_rx_credits() {
        let (mut server, dlci) = established_server(2);
        // PN response granted 15 credits to the phone.
        assert_eq!(server.rx_credits_left(dlci), Some(15));
        let mut credit_frames = 0;
        for i in 1..=11u8 {
            let (o, ev) = server.feed(&ts0710::uih(dlci, true, b"x", None));
            assert_eq!(ev.len(), 1, "frame {i}");
            for f in &o {
                let f = ts0710::parse_one(f).unwrap();
                assert!(f.accepted());
                if f.kind == Kind::Uih && f.credit.is_some() {
                    credit_frames += 1;
                    assert_eq!(f.dlci(), dlci);
                    assert_eq!(f.credit, Some(GRANTED_CREDITS));
                    assert!(!f.cr(), "responder UIH has C/R=0");
                    assert!(f.payload.is_empty());
                }
            }
            if i <= 10 {
                assert_eq!(credit_frames, 0, "no replenish before credits drop below 5 (i={i})");
            }
        }
        assert_eq!(credit_frames, 1, "one replenish after the 11th frame");
        assert_eq!(server.rx_credits_left(dlci), Some(15 - 11 + 15));
    }

    #[test]
    fn server_does_not_replenish_without_credit_flow_control() {
        let mut server = ServerSession::new();
        let dlci = 5u8;
        let pn_cmd = phone_pn(dlci, 0x00, 0); // flow_ctrl = 0
        let _ = server.feed(&pn_cmd);
        let _ = server.feed(&ts0710::sabm(dlci, true));
        for _ in 0..20 {
            let (o, _) = server.feed(&ts0710::uih(dlci, true, b"y", None));
            assert!(o.is_empty(), "no credit frames when flow control is off");
        }
    }

    #[test]
    fn bad_fcs_frames_are_dropped_without_events_or_replies() {
        let (mut server, dlci) = established_server(2);
        let before = server.bad_frames();
        // Corrupt data frame (flip FCS).
        let mut bad_data = ts0710::uih(dlci, true, b"payload", None);
        *bad_data.last_mut().unwrap() ^= 0xff;
        let (o, ev) = server.feed(&bad_data);
        assert!(o.is_empty() && ev.is_empty());
        // Corrupt SABM (wrong FCS): no UA.
        let mut bad_sabm = ts0710::sabm(9, true);
        *bad_sabm.last_mut().unwrap() ^= 1;
        let (o, ev) = server.feed(&bad_sabm);
        assert!(o.is_empty() && ev.is_empty());
        // Corrupt PN command: no PN response.
        let mut bad_pn = phone_pn(11, 0xf0, 0);
        *bad_pn.last_mut().unwrap() ^= 1;
        let (o, ev) = server.feed(&bad_pn);
        assert!(o.is_empty() && ev.is_empty());
        assert_eq!(server.bad_frames(), before + 3);
        // A valid frame right after is still processed normally.
        let (_, ev) = server.feed(&ts0710::uih(dlci, true, b"ok", None));
        assert_eq!(ev, vec![Event::Data { dlci, data: b"ok".to_vec() }]);

        // Client side.
        let mut client = established_client(1);
        let mut bad = ts0710::uih(2, true, b"zz", None);
        *bad.last_mut().unwrap() ^= 1;
        let (o, ev) = client.feed(&bad);
        assert!(o.is_empty() && ev.is_empty());
        assert_eq!(client.bad_frames(), 1);
    }

    #[test]
    fn server_truncated_then_complete_frames_are_buffered() {
        let mut server = ServerSession::new();
        let sabm = ts0710::sabm((1u8 << 1) | 1, true);
        let (o, ev) = server.feed(&sabm[..2]);
        assert!(o.is_empty() && ev.is_empty());
        let (o, ev) = server.feed(&sabm[2..]);
        assert_eq!(ev, vec![Event::Established { dlci: 3 }]);
        assert_eq!(o.len(), 2);
    }

    #[test]
    fn server_tx_respects_negotiated_credits_and_mtu() {
        // Re-review P0-1: PN MTU 64 + initial credits 1 -> exactly one frame of
        // at most 64 bytes, the rest waits for credits granted by UIH P/F.
        let mut server = ServerSession::new();
        let dlci = 5u8;
        let _ = server.feed(&phone_pn_mtu(dlci, 0xf0, 1, 64));
        let _ = server.feed(&ts0710::sabm(dlci, true));
        assert_eq!(server.tx_credits(dlci), Some(1));
        let data: Vec<u8> = (0..250u32).map(|i| (i % 251) as u8).collect();
        let out = server.send(dlci, &data);
        assert_eq!(out.len(), 1, "only one credit -> one frame");
        let f = ts0710::parse_one(&out[0]).unwrap();
        assert!(f.accepted());
        assert_eq!(f.payload.len(), 64, "frame must not exceed the negotiated MTU 64");
        assert_eq!(&f.payload[..], &data[..64]);
        assert_eq!(server.tx_credits(dlci), Some(0));
        // No credit -> send() produces nothing, data stays queued.
        assert!(server.send(dlci, b"").is_empty());
        let mut received: Vec<u8> = f.payload.clone();
        // Grant credits one at a time: each yields one frame of <= 64 bytes.
        for expected_len in [64usize, 64, 58] {
            let (o, _) = server.feed(&ts0710::uih(dlci, true, &[], Some(1)));
            assert_eq!(o.len(), 1, "each granted credit releases exactly one frame");
            let f = ts0710::parse_one(&o[0]).unwrap();
            assert!(f.accepted());
            assert_eq!(f.dlci(), dlci);
            assert!(!f.cr());
            assert_eq!(f.payload.len(), expected_len);
            received.extend_from_slice(&f.payload);
            assert_eq!(server.tx_credits(dlci), Some(0));
        }
        assert_eq!(received, data, "reassembled payload equals the queued bytes");
        // Queue drained: more credits produce nothing.
        let (o, _) = server.feed(&ts0710::uih(dlci, true, &[], Some(2)));
        assert!(o.is_empty());
        assert_eq!(server.tx_credits(dlci), Some(2));
    }

    #[test]
    fn server_two_dlcs_gate_independently_and_one_close_keeps_the_other() {
        let mut server = ServerSession::new();
        let a = (2u8 << 1) | 1;
        let b = (3u8 << 1) | 1;
        // A gets 0 credits and MTU 100; B gets 2 credits and MTU 666.
        let _ = server.feed(&phone_pn_mtu(a, 0xf0, 0, 100));
        let _ = server.feed(&phone_pn_mtu(b, 0xf0, 2, 666));
        let _ = server.feed(&ts0710::sabm(a, true));
        let _ = server.feed(&ts0710::sabm(b, true));
        // A is blocked (no credit) while B flows: two 120-byte chunks.
        let out_a = server.send(a, &[0xaa; 150]);
        assert!(out_a.is_empty(), "A has no credits");
        let out_b = server.send(b, &[0xbb; 200]);
        assert_eq!(out_b.len(), 2);
        let mut sizes = Vec::new();
        for f in &out_b {
            let f = ts0710::parse_one(f).unwrap();
            assert!(f.accepted());
            assert_eq!(f.dlci(), b);
            sizes.push(f.payload.len());
        }
        assert_eq!(sizes, vec![120, 80]);
        assert_eq!(server.tx_credits(b), Some(0));
        assert_eq!(server.tx_credits(a), Some(0));
        // One credit for A releases one frame capped at A's MTU 100.
        let (o, _) = server.feed(&ts0710::uih(a, true, &[], Some(1)));
        assert_eq!(o.len(), 1);
        let fa = ts0710::parse_one(&o[0]).unwrap();
        assert_eq!(fa.dlci(), a);
        assert_eq!(fa.payload.len(), 100);
        // Closing A (DISC) leaves B usable; A's pending data is discarded.
        let (o, ev) = server.feed(&ts0710::disc(a, true));
        assert_eq!(ev, vec![Event::Closed { dlci: a }]);
        assert_eq!(o.len(), 1);
        assert_eq!(ts0710::parse_one(&o[0]).unwrap().kind, Kind::Ua);
        assert!(server.send(a, b"late").is_empty());
        // Re-open the same DLCI on the same multiplexer (phone reconnects a channel).
        let (_, ev) = server.feed(&phone_pn_mtu(a, 0xf0, 1, 80));
        assert!(ev.is_empty());
        let (_, ev) = server.feed(&ts0710::sabm(a, true));
        assert_eq!(ev, vec![Event::Established { dlci: a }]);
        let reopened = server.send(a, &[0xcc; 150]);
        assert_eq!(reopened.len(), 1);
        let fr = ts0710::parse_one(&reopened[0]).unwrap();
        assert_eq!((fr.dlci(), fr.payload.len()), (a, 80));
        // B still flows after A's DISC/reopen: its earlier queue is drained, so the
        // granted credit is banked and pays for the next send.
        let (o, _) = server.feed(&ts0710::uih(b, true, &[], Some(1)));
        assert!(o.is_empty());
        assert_eq!(server.tx_credits(b), Some(1));
        let out_b2 = server.send(b, b"more");
        assert_eq!(out_b2.len(), 1);
        let fb2 = ts0710::parse_one(&out_b2[0]).unwrap();
        assert_eq!((fb2.dlci(), fb2.payload.as_slice()), (b, &b"more"[..]));
    }

    #[test]
    fn server_holds_tx_until_pn_grants_credits() {
        // PN with 0 credits (some peers do this) must not emit data frames.
        let (mut server, dlci) = {
            let mut server = ServerSession::new();
            let dlci = 5u8;
            let _ = server.feed(&phone_pn(dlci, 0xf0, 0));
            let _ = server.feed(&ts0710::sabm(dlci, true));
            (server, dlci)
        };
        assert_eq!(server.tx_credits(dlci), Some(0));
        assert!(server.send(dlci, b"hello").is_empty());
        let (o, _) = server.feed(&ts0710::uih(dlci, true, &[], Some(3)));
        assert_eq!(o.len(), 1);
        assert_eq!(ts0710::parse_one(&o[0]).unwrap().payload, b"hello");
        assert_eq!(server.tx_credits(dlci), Some(2));
    }

    // Phone is mux acceptor: its SABM/DISC commands carry C/R=0, UA/DM responses
    // C/R=1, and all its UIH frames carry outer C/R=0 (AOSP RFCOMM_CR(false, ...)).
    fn phone_sabm_cmd(dlci: u8) -> Vec<u8> {
        ts0710::sabm(dlci, false)
    }

    fn phone_disc_cmd(dlci: u8) -> Vec<u8> {
        ts0710::disc(dlci, false)
    }

    fn phone_dm_rsp(dlci: u8) -> Vec<u8> {
        ts0710::encode(ts0710::address(true, dlci), ts0710::DM | ts0710::PF_BIT, None, &[])
    }

    fn phone_uih_data(dlci: u8, payload: &[u8], credit: Option<u8>) -> Vec<u8> {
        ts0710::uih(dlci, false, payload, credit)
    }

    #[test]
    fn client_mux_and_server_session_loopback_two_dlcs_first_pairing_shape() {
        // Mirrors the working inbound shape (phone <-> car on ONE multiplexer
        // carrying control + business DLCIs) with our ClientMux as initiator
        // and ServerSession as the responder peer.
        let mut client = ClientMux::new();
        let mut server = ServerSession::new();
        let mut pending = client.startup();
        pending.extend(client.open_dlci(ClientMux::dlci_for_channel(23)));
        pending.extend(client.open_dlci(ClientMux::dlci_for_channel(24)));
        let mut established = Vec::new();
        for _ in 0..16 {
            let mut next_to_server = Vec::new();
            for f in pending.drain(..) {
                let (o, ev) = server.feed(&f);
                next_to_server.extend(o);
                for e in ev {
                    if let Event::Established { dlci } = e {
                        established.push((dlci, "server"));
                    }
                }
            }
            let mut next_to_client = Vec::new();
            for f in next_to_server.drain(..) {
                let (o, ev) = client.feed(&f);
                next_to_client.extend(o);
                for e in ev {
                    if let ClientEvent::Established { dlci } = e {
                        established.push((dlci, "client"));
                    }
                }
            }
            pending = next_to_client;
            if client.active_dlcis().len() == 2 && server.active_dlcis().len() == 2 && pending.is_empty() {
                break;
            }
        }
        assert_eq!(client.active_dlcis(), vec![46, 48]);
        assert_eq!(server.active_dlcis(), vec![46, 48]);
        assert_eq!(established.iter().filter(|(_, who)| *who == "client").count(), 2);
        assert_eq!(established.iter().filter(|(_, who)| *who == "server").count(), 2);

        // Bidirectional data on both DLCs uses the same connection without mixing.
        for (dlci, msg_c2s, msg_s2c) in [(46u8, &b"ctrl-c2s"[..], &b"ctrl-s2c"[..]), (48u8, &b"biz-c2s"[..], &b"biz-s2c"[..])] {
            let out = client.send(dlci, msg_c2s);
            assert_eq!(out.len(), 1);
            let (o, ev) = server.feed(&out[0]);
            assert!(o.is_empty());
            assert_eq!(ev, vec![Event::Data { dlci, data: msg_c2s.to_vec() }]);
            let out = server.send(dlci, msg_s2c);
            assert_eq!(out.len(), 1);
            let (o, ev) = client.feed(&out[0]);
            assert!(o.is_empty());
            assert_eq!(ev, vec![ClientEvent::Data { dlci, data: msg_s2c.to_vec() }]);
        }
        // Closing business (48) leaves control (46) alive on both sides.
        let (o, ev) = client.feed(&phone_disc_cmd(48));
        assert_eq!(ev, vec![ClientEvent::DlcClosed { dlci: 48, reason: DlcCloseReason::Disc, stage: "established" }]);
        for f in o {
            let _ = server.feed(&f);
        }
        assert!(!client.is_closed());
        assert_eq!(client.active_dlcis(), vec![46]);
        let out = client.send(46, b"control-after-biz-close");
        let (_, ev) = server.feed(&out[0]);
        assert_eq!(ev, vec![Event::Data { dlci: 46, data: b"control-after-biz-close".to_vec() }]);
    }

    #[test]
    fn client_mux_sabm_pn_sabm_ua_msc_strict_order_and_mcc_address_bits() {
        let mut c = ClientMux::new();
        let dlci = ClientMux::dlci_for_channel(23); // 46
        assert_eq!(dlci, 46);
        let start = c.startup();
        assert_eq!(start, vec![ts0710::sabm(0, true)]);
        let o = c.open_dlci(dlci);
        assert!(o.is_empty(), "mux not up: PN must wait for UA(0)");
        // Early UA(46) before PN response is ignored (no Established).
        let (o, ev) = c.feed(&phone_ua(dlci));
        assert!(o.is_empty() && ev.is_empty());
        assert!(!c.is_established(dlci) && !c.is_mux_ok());

        // UA(0) arrives: PN command emitted, still no SABM(46).
        let (o, ev) = c.feed(&ts0710::ua_reply(0x03));
        assert!(ev.is_empty());
        assert_eq!(o.len(), 1);
        assert!(c.is_mux_ok());
        let f = ts0710::parse_one(&o[0]).unwrap();
        assert_eq!(f.address, 0x03, "outgoing MCC UIH on mux has outer C/R=1, dlci=0");
        let m = parse_mcc(&f.payload).unwrap();
        assert!(m.is_cmd && m.mtype == 0x20);
        let pn = parse_pn(&m.data).unwrap();
        assert_eq!(pn.dlci, 46);
        assert_eq!(pn.flow, PN_CL_CBFC_I);
        assert_eq!(pn.credits, GRANTED_CREDITS);

        // PN response arrives: exactly one SABM(46), no second PN.
        let (o, ev) = c.feed(&phone_pn_rsp(dlci, PN_CL_CBFC_R, 7, 666));
        assert!(ev.is_empty());
        assert_eq!(o.len(), 1);
        let sabm = ts0710::parse_one(&o[0]).unwrap();
        assert_eq!(sabm.kind, Kind::Sabm);
        assert_eq!(sabm.address, ts0710::address(true, dlci));
        assert!(sabm.p_or_f);

        // Duplicate PN response while waiting for UA must not re-send SABM.
        let (o, _) = c.feed(&phone_pn_rsp(dlci, PN_CL_CBFC_R, 7, 666));
        assert!(o.is_empty(), "duplicate PN response must not emit a second SABM");

        // Data queued before UA is held back until Established.
        assert!(c.send(dlci, b"early").is_empty());
        let (o, ev) = c.feed(&phone_ua(dlci));
        assert_eq!(ev, vec![ClientEvent::Established { dlci }]);
        // MSC command + queued data ("early"), both under credit budget 7.
        assert_eq!(o.len(), 2);
        let m0 = ts0710::parse_one(&o[0]).unwrap();
        assert_eq!(m0.address, 0x03, "MSC command UIH outer C/R=1");
        let mcc0 = parse_mcc(&m0.payload).unwrap();
        assert!(mcc0.is_cmd && mcc0.mtype == 0x38);
        assert_eq!(mcc0.data[0], ts0710::address(true, dlci));
        let data_f = ts0710::parse_one(&o[1]).unwrap();
        assert_eq!(data_f.kind, Kind::Uih);
        assert!(!data_f.p_or_f, "credit-mode data UIH has P/F=0 (no credit byte)");
        assert_eq!(data_f.payload, b"early");

        // Duplicate UA does not re-fire Established or re-send MSC.
        let (o, ev) = c.feed(&phone_ua(dlci));
        assert!(o.is_empty() && ev.is_empty());
        assert_eq!(c.tx_credits(dlci), Some(6));
    }

    #[test]
    fn client_mux_two_dlcs_share_one_connection_and_close_independently() {
        // control = channel 23 (dlci 46), business = channel 24 (dlci 48) or any
        // SDP-negotiated business channel (e.g. 17 -> dlci 34).
        let (mut c, _) = establish_mux_with(&[
            (23, PN_CL_CBFC_R, GRANTED_CREDITS, 666),
            (17, PN_CL_CBFC_R, GRANTED_CREDITS, 666),
        ]);
        assert!(c.is_mux_ok() && !c.is_closed());
        assert_eq!(c.active_dlcis(), vec![34, 46]);

        // Bidirectional isolated data on both DLCs over the same mux.
        let (o, ev) = c.feed(&phone_uih_data(46, b"ctrl-rx", None));
        assert_eq!(ev, vec![ClientEvent::Data { dlci: 46, data: b"ctrl-rx".to_vec() }]);
        assert_eq!(o.len(), 0, "15 rx credits not near threshold; no credit reply yet");
        let (o, ev) = c.feed(&phone_uih_data(34, b"biz-rx", None));
        assert_eq!(ev, vec![ClientEvent::Data { dlci: 34, data: b"biz-rx".to_vec() }]);
        assert_eq!(o.len(), 0);
        assert_eq!(c.send(46, b"ctrl-tx").len(), 1);
        assert_eq!(c.send(34, b"biz-tx").len(), 1);

        // Closing business (DISC from phone) sends UA and leaves mux + control alive.
        let (o, ev) = c.feed(&phone_disc_cmd(34));
        // UA must carry C/R=0 (our response address) and valid FCS.
        assert_eq!(ts0710::parse_one(&o[0]).unwrap().address, ts0710::address(false, 34));
        assert!(ts0710::parse_one(&o[0]).unwrap().accepted());
        assert_eq!(ev, vec![ClientEvent::DlcClosed { dlci: 34, reason: DlcCloseReason::Disc, stage: "established" }]);
        assert!(!c.is_closed());
        assert!(c.is_established(46));
        assert!(!c.has_dlc(34));

        // Control still exchanges data afterwards.
        let out = c.send(46, b"still-alive");
        assert_eq!(out.len(), 1);
        assert_eq!(ts0710::parse_one(&out[0]).unwrap().payload, b"still-alive");
        let (_, ev) = c.feed(&phone_uih_data(46, b"still-rx", None));
        assert_eq!(ev, vec![ClientEvent::Data { dlci: 46, data: b"still-rx".to_vec() }]);

        // Re-opening business on the same mux works without a new mux SABM.
        let o = c.open_dlci(34);
        assert_eq!(o.len(), 1);
        assert_eq!(ts0710::parse_one(&o[0]).unwrap().kind, Kind::Uih); // PN cmd, not SABM(0)
        let (o, _) = c.feed(&phone_pn_rsp(34, PN_CL_CBFC_R, 5, 666));
        assert_eq!(o.len(), 1);
        assert_eq!(ts0710::parse_one(&o[0]).unwrap().dlci(), 34);
        let (_, ev) = c.feed(&phone_ua(34));
        assert_eq!(ev, vec![ClientEvent::Established { dlci: 34 }]);

        // Local backend closing business calls close_dlc(34): only DISC(34), mux stays.
        let o = c.close_dlc(34);
        assert_eq!(o, vec![ts0710::disc(34, true)]);
        assert!(!c.is_closed());
        assert!(c.is_established(46));

        // DM on business rejects just business, mux stays.
        let _ = c.open_dlci(34);
        let (o, ev) = c.feed(&phone_dm_rsp(34));
        assert!(o.is_empty());
        assert_eq!(ev, vec![ClientEvent::DlcClosed { dlci: 34, reason: DlcCloseReason::Dm, stage: "pn_rsp" }]); // rejected during PN of the re-opened DLCI
        assert!(!c.is_closed() && c.is_established(46));

        // DISC(0) closes the whole mux and reports closed for every open DLC.
        let (o, ev) = c.feed(&ts0710::disc(0, false));
        assert_eq!(o.len(), 1);
        assert_eq!(ts0710::parse_one(&o[0]).unwrap().address, ts0710::address(false, 0));
        assert_eq!(ts0710::parse_one(&o[0]).unwrap().kind, Kind::Ua);
        assert!(c.is_closed());
        assert!(ev.contains(&ClientEvent::DlcClosed { dlci: 46, reason: DlcCloseReason::Mux(MuxCloseReason::Disc), stage: "mux" }));
        assert!(ev.contains(&ClientEvent::MuxClosed { reason: MuxCloseReason::Disc }));
        // Further input after close is inert.
        assert_eq!(c.feed(&phone_ua(46)), (Vec::new(), Vec::new()));
    }

    #[test]
    fn client_mux_credit_budget_assigns_once_and_replenishes_rx_in_bulk() {
        // Peer grants us 2 initial send credits (k=2); we grant peer 15.
        let (mut c, _) = establish_mux_with(&[(23, PN_CL_CBFC_R, 2, 666)]);
        assert_eq!(c.tx_credits(46), Some(2));
        assert_eq!(c.rx_credits_left(46), Some(GRANTED_CREDITS as u32));
        // Sending 100 bytes with 2 credits and MTU 666 goes out as ONE frame
        // (fits in MTU), leaving 1 credit (1 credit == 1 frame, not per byte).
        assert_eq!(c.send(46, &[1u8; 100]).len(), 1);
        assert_eq!(c.tx_credits(46), Some(1));
        // 300 bytes -> 120 + 120 (2 frames needs 2 credits; only 1 left -> 120 + 120 = 240? no: 1 frame of 120)
        let rest = c.send(46, &[2u8; 300]);
        assert_eq!(rest.len(), 1);
        assert_eq!(rest[0].len(), 120 + 4); // header 3 + payload 120 + fcs 1 (len<128)
        assert_eq!(c.tx_credits(46), Some(0));
        assert!(c.send(46, b"blocked").is_empty(), "0 credits blocks TX");

        // Credit-only UIH from phone grants +2 credits -> releases queued frames.
        let (o, ev) = c.feed(&phone_uih_data(46, &[], Some(2)));
        assert!(ev.is_empty());
        assert_eq!(o.len(), 2, "one credit per frame: 2 credits -> 2 frames (120+60)");
        assert_eq!(ts0710::parse_one(&o[0]).unwrap().payload.len(), 120);
        assert_eq!(ts0710::parse_one(&o[1]).unwrap().payload.len(), 67); // remaining 180 - 120 + 7 ("blocked" also queued)
        assert_eq!(c.tx_credits(46), Some(0));

        // Incoming peer data decrements rx credits and batch-replenishes below 5.
        let mut total_credit_granted = 0u32;
        for i in 1..=11u8 {
            let (o, ev) = c.feed(&phone_uih_data(46, &[i], None));
            assert_eq!(ev.len(), 1);
            for f in &o {
                let pf = ts0710::parse_one(f).unwrap();
                if pf.credit.is_some() {
                    assert!(pf.p_or_f, "credit frame sets P/F=1");
                    assert_eq!(pf.address, ts0710::address(true, 46), "credit UIH outer C/R=1");
                    assert!(pf.payload.is_empty());
                    total_credit_granted += pf.credit.unwrap() as u32;
                }
            }
        }
        assert!(total_credit_granted > 0, "rx credits replenished after dropping below threshold");
        // Expected balance: started at 15, spent 11, received total_credit_granted.
        assert_eq!(c.rx_credits_left(46), Some(15 - 11 + total_credit_granted));
    }

    #[test]
    fn client_mux_basic_mode_no_credit_gating_and_no_credit_bytes() {
        let (mut c, _) = establish_mux_with(&[(23, PN_CL_BASIC, 0, 512)]);
        assert_eq!(c.dlci_credit_mode(46), Some(false));
        assert_eq!(c.tx_credits(46), Some(0));
        let out = c.send(46, &vec![0x55u8; 600]);
        assert_eq!(out.len(), 5, "600 bytes in MTU 512 chunks of 120 -> 5 frames, no credit gate");
        for f in &out {
            let pf = ts0710::parse_one(f).unwrap();
            assert!(!pf.p_or_f, "basic data UIH has P/F=0");
            assert_eq!(pf.credit, None);
        }
        // Receiving data in basic mode must NOT emit credit UIH frames.
        for _ in 0..20 {
            let (o, ev) = c.feed(&phone_uih_data(46, b"data", None));
            assert!(o.is_empty(), "no credit replenishment in basic TS 07.10 mode");
            assert_eq!(ev.len(), 1);
        }
        // Even a stray UIH with P/F=1 credit octet in basic mode is ignored for TX credits.
        let _ = c.feed(&phone_uih_data(46, &[], Some(9)));
        assert_eq!(c.tx_credits(46), Some(0));
        assert_eq!(c.send(46, &vec![0u8; 1000]).len(), 9);
    }

    #[test]
    fn client_mux_mtu_from_pn_caps_frames_and_invalid_mtu_falls_back() {
        let (mut c, _) = establish_mux_with(&[(23, PN_CL_CBFC_R, 15, 64)]);
        let out = c.send(46, &vec![0x11u8; 200]);
        assert_eq!(out.len(), 4, "200 bytes / 64 MTU -> 64+64+64+8 (capped by credits 15)");
        for (i, f) in out.iter().enumerate() {
            let pf = ts0710::parse_one(f).unwrap();
            assert!(pf.accepted());
            assert_eq!(pf.payload.len(), if i < 3 { 64 } else { 8 });
        }
        // Separate DLC with invalid MTU=0 falls back to default 666 (chunks of 120).
        let (mut c2, _) = establish_mux_with(&[(23, PN_CL_CBFC_R, 15, 0)]);
        assert_eq!(c2.peer_mtu(46), Some(666));
        let out = c2.send(46, &vec![0x22u8; 250]);
        assert_eq!(out.len(), 3);
        assert_eq!(ts0710::parse_one(&out[0]).unwrap().payload.len(), 120);
    }

    #[test]
    fn client_mux_ignores_foreign_pn_rsp_and_answers_peer_pn_cmd_and_msc() {
        let (mut c, _) = establish_mux_with(&[(23, PN_CL_CBFC_R, 5, 666)]);
        // PN response for a DLCI we never opened: ignored, does not allocate or SABM.
        let (o, _) = c.feed(&phone_pn_rsp(99, PN_CL_CBFC_R, 15, 666));
        assert!(o.is_empty());
        assert!(!c.has_dlc(99));

        // Peer-originated PN command for odd DLCI 47 (peer-initiated port): we answer PN rsp,
        // do NOT mark established yet, and set tx_credits to peer's granted k.
        let pn_peer_cmd = mcc_frame(false, true, 0x20, &pn_payload(47, PN_CL_CBFC_I, 0, 800, 9));
        let (o, ev) = c.feed(&pn_peer_cmd);
        assert!(ev.is_empty(), "PN command alone does not establish DLC before SABM");
        assert_eq!(o.len(), 1);
        let pf = ts0710::parse_one(&o[0]).unwrap();
        assert_eq!(pf.address, 0x03, "PN response UIH outer C/R=1");
        let m = parse_mcc(&pf.payload).unwrap();
        assert!(!m.is_cmd && m.mtype == 0x20, "PN response has MCC cr_m=0 (response)");
        let pr = parse_pn(&m.data).unwrap();
        assert_eq!(pr.flow, PN_CL_CBFC_R, "responder answers CBFC_I with CBFC_R");
        assert_eq!(pr.credits, GRANTED_CREDITS, "response k grants peer credits to send to us");
        assert!(!c.is_established(47));

        // Peer now sends SABM(47) -> we reply UA (C/R=0), MSC cmd, Established.
        let (o, ev) = c.feed(&phone_sabm_cmd(47));
        assert_eq!(ev, vec![ClientEvent::Established { dlci: 47 }]);
        assert!(o.len() >= 2);
        assert_eq!(ts0710::parse_one(&o[0]).unwrap().kind, Kind::Ua);
        assert!(!ts0710::parse_one(&o[0]).unwrap().cr(), "UA response address C/R=0");
        assert_eq!(c.tx_credits(47), Some(9));

        // MSC command from peer -> echoed as MSC response (cr_m=0, outer C/R=1).
        let msc_cmd = mcc_frame(false, true, 0x38, &[ts0710::address(true, 47), 0x8d]);
        let (o, _) = c.feed(&msc_cmd);
        assert_eq!(o.len(), 1);
        let pf = ts0710::parse_one(&o[0]).unwrap();
        assert_eq!(pf.address, 0x03);
        let m = parse_mcc(&pf.payload).unwrap();
        assert!(!m.is_cmd && m.mtype == 0x38);

        // FCOFF (mtype 0x18 -> mo 0x60+) pauses outgoing user data; FCON resumes it.
        assert_eq!(c.send(46, b"before-fcoff").len(), 1);
        let (o_fcoff, _) = c.feed(&mcc_frame(false, true, 0x18, &[]));
        assert!(o_fcoff.iter().any(|f| parse_mcc(&ts0710::parse_one(f).unwrap().payload).is_some_and(|m| m.mtype == 0x18 && !m.is_cmd)));
        assert!(c.send(46, b"must-wait").is_empty(), "FCOFF throttles TX across mux");
        let (o_fcon, _) = c.feed(&mcc_frame(false, true, 0x28, &[]));
        assert!(o_fcon.iter().any(|f| ts0710::parse_one(f).unwrap().payload.len() == b"must-wait".len()), "FCON flushes queued data");

        // Malformed PN MCC length: ignored without panic.
        let bad_pn = mcc_frame(false, false, 0x20, &[46]);
        let (o, ev) = c.feed(&bad_pn);
        assert!(o.is_empty() && ev.is_empty());
    }

    #[test]
    fn client_mux_dm0_and_disc0_close_whole_mux_with_events_for_all_dlcs() {
        let (mut c, _) = establish_mux_with(&[(23, PN_CL_CBFC_R, 15, 666), (24, PN_CL_CBFC_R, 15, 666)]);
        let (o, ev) = c.feed(&phone_dm_rsp(0));
        assert!(o.is_empty(), "DM is not acknowledged with UA");
        assert!(c.is_closed());
        assert_eq!(c.close_reason(), Some(&MuxCloseReason::Dm));
        assert!(ev.contains(&ClientEvent::MuxClosed { reason: MuxCloseReason::Dm }));
        assert_eq!(ev.iter().filter(|e| matches!(e, ClientEvent::DlcClosed { .. })).count(), 2);

        // open_dlci on closed mux is a no-op.
        assert!(c.open_dlci(48).is_empty());
    }

    #[test]
    fn client_mux_handles_fragmented_and_coalesced_l2cap_reads() {
        let (mut c, _) = establish_mux_with(&[(23, PN_CL_CBFC_R, 15, 666)]);
        // Coalesced: two UIH frames in a single L2CAP packet.
        let f1 = phone_uih_data(46, b"hello ", None);
        let f2 = phone_uih_data(46, b"world", None);
        let mut both = f1.clone();
        both.extend_from_slice(&f2);
        let (o, ev) = c.feed(&both);
        assert_eq!(ev, vec![
            ClientEvent::Data { dlci: 46, data: b"hello ".to_vec() },
            ClientEvent::Data { dlci: 46, data: b"world".to_vec() },
        ]);
        assert!(o.is_empty());

        // Fragmented: 1 byte at a time for a 200-byte UIH.
        let big = vec![0xabu8; 200];
        let frame = phone_uih_data(46, &big, None);
        let mut collected = Vec::new();
        for (i, b) in frame.iter().enumerate() {
            let (_, ev) = c.feed(std::slice::from_ref(b));
            if i + 1 < frame.len() {
                assert!(ev.is_empty(), "no premature delivery on partial frame");
            }
            for e in ev {
                if let ClientEvent::Data { data, .. } = e {
                    collected = data;
                }
            }
        }
        assert_eq!(collected, big);
    }

    #[test]
    fn client_mux_bad_fcs_ua_does_not_open_mux() {
        let mut c = ClientMux::new();
        let _ = c.open_dlci(46);
        let mut ua = ts0710::ua_reply(0x03);
        *ua.last_mut().unwrap() ^= 0xff;
        let (o, ev) = c.feed(&ua);
        assert!(o.is_empty() && ev.is_empty());
        assert!(!c.is_mux_ok());
        assert_eq!(c.bad_frames(), 1);
    }

    #[test]
    fn client_mux_reopen_same_dlci_after_peer_close_works() {
        let (mut c, _) = establish_mux_with(&[(23, PN_CL_CBFC_R, 15, 666)]);
        let (_, ev) = c.feed(&phone_disc_cmd(46));
        assert_eq!(ev, vec![ClientEvent::DlcClosed { dlci: 46, reason: DlcCloseReason::Disc, stage: "established" }]);
        assert!(!c.has_dlc(46));
        // Reopen: goes through PN -> SABM -> UA cleanly again.
        let o = c.open_dlci(46);
        assert_eq!(o.len(), 1);
        assert_eq!(ts0710::parse_one(&o[0]).unwrap().kind, Kind::Uih);
        let (o, _) = c.feed(&phone_pn_rsp(46, PN_CL_CBFC_R, 15, 666));
        assert_eq!(ts0710::parse_one(&o[0]).unwrap().kind, Kind::Sabm);
        let (_, ev) = c.feed(&phone_ua(46));
        assert_eq!(ev, vec![ClientEvent::Established { dlci: 46 }]);
        // Late duplicate close for already-removed DLC is ignored.
        let (_, ev) = c.feed(&phone_dm_rsp(48));
        assert!(ev.is_empty());
    }

}
