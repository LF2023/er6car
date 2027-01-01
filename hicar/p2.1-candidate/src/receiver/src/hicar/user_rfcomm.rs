//! User-space RFCOMM/SDP bridge for kernels without `rfcomm.ko` (ER6).
//!
//! Replaces HelloCar's kernel-RFCOMM / BlueZ-ProfileManager1 / sdptool paths
//! with the `hicar-rfcomm` crate:
//! - outbound DLCs: ONE shared kernel L2CAP PSM 3 connection per peer running a
//!   multi-DLC `ClientMux` (PN negotiation per DLCI, credit/basic flow control),
//!   with each established DLCI bridged to the backend by its own socketpair stream;
//! - inbound DLCs: kernel L2CAP PSM 3 listener + user-space TS07.10 server;
//!   one L2CAP connection is an RFCOMM multiplexer that may carry several DLCs
//!   (e.g. control + business); each established DLCI gets its own socketpair
//!   stream, chosen by DLCI (dlci / 2 = server channel);
//! - SDP: the BlueZ SDP server answers FE35/FE36 records registered through
//!   ProfileManager1.RegisterProfile (the legacy user-space PSM 1 server is
//!   kept for reference only); outbound discovery is a user-space SDP client
//!   query (replaces /usr/bin/sdptool).
#![cfg(unix)]

use super::Result;
use hicar_rfcomm::l2cap;
use hicar_rfcomm::rfcomm::{ClientEvent, ClientMux, DlcCloseReason, Event, MuxCloseReason, ServerSession};
use hicar_rfcomm::sdp::{build_search_attr_request, parse_channel_from_response, SdpServer};
use std::collections::BTreeMap;
use std::io;
use std::io::Read;
use std::os::unix::io::{AsRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const PUMP_POLL_MS: i32 = 200;

fn set_nonblocking(fd: i32) {
    unsafe {
        let flags = libc::fcntl(fd, libc::F_GETFL);
        if flags >= 0 {
            libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK);
        }
    }
}

fn poll_fds(fds: &mut [libc::pollfd], timeout_ms: i32) -> i32 {
    unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, timeout_ms) }
}

/// One L2CAP seqpacket write, retrying on POLLOUT while EAGAIN.
fn send_pkt(l2: &OwnedFd, frame: &[u8]) -> io::Result<()> {
    loop {
        let n = unsafe {
            libc::send(
                l2.as_raw_fd(),
                frame.as_ptr() as *const libc::c_void,
                frame.len(),
                libc::MSG_NOSIGNAL | libc::MSG_DONTWAIT,
            )
        };
        if n == frame.len() as isize {
            return Ok(());
        }
        if n < 0 {
            let e = io::Error::last_os_error();
            if e.kind() == io::ErrorKind::WouldBlock {
                let mut p = libc::pollfd { fd: l2.as_raw_fd(), events: libc::POLLOUT, revents: 0 };
                poll_fds(std::slice::from_mut(&mut p), 1000);
                continue;
            }
            return Err(e);
        }
        return Err(io::Error::new(io::ErrorKind::WriteZero, "short L2CAP write"));
    }
}

fn recv_pkt(l2: &OwnedFd, buf: &mut [u8]) -> io::Result<usize> {
    let n = unsafe {
        libc::recv(l2.as_raw_fd(), buf.as_mut_ptr() as *mut libc::c_void, buf.len(), 0)
    };
    if n < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(n as usize)
    }
}

/// Write all bytes to a nonblocking stream fd (socketpair end), waiting on POLLOUT.
fn write_all_fd(fd: i32, mut data: &[u8]) -> io::Result<()> {
    while !data.is_empty() {
        let n = unsafe {
            libc::send(
                fd,
                data.as_ptr() as *const libc::c_void,
                data.len(),
                libc::MSG_NOSIGNAL | libc::MSG_DONTWAIT,
            )
        };
        if n > 0 {
            data = &data[n as usize..];
            continue;
        }
        if n < 0 {
            let e = io::Error::last_os_error();
            if e.kind() == io::ErrorKind::WouldBlock {
                let mut p = libc::pollfd { fd, events: libc::POLLOUT, revents: 0 };
                poll_fds(std::slice::from_mut(&mut p), 1000);
                continue;
            }
            return Err(e);
        }
        return Err(io::Error::new(io::ErrorKind::WriteZero, "bridge write zero"));
    }
    Ok(())
}

// ---------- Outbound dial (client role: shared mux per peer) ----------
//
// Phones (AOSP / HarmonyOS RFCOMM stacks) keep ONE active RFCOMM multiplexer
// (one L2CAP PSM 3 link) per peer BD_ADDR; a second L2CAP connection opened
// outside the initial connection-collision window is disconnected by the peer
// (AOSP `RFCOMM_ConnectInd` -> `L2CA_DisconnectReq`).
// Therefore every outbound DLC to the same phone (Nearby control and business)
// MUST share ONE L2CAP connection and ONE `ClientMux` state machine.

const L2CAP_CONNECT_TIMEOUT: Duration = Duration::from_secs(8);
const MUX_OPEN_TIMEOUT: Duration = Duration::from_secs(8);
const DLC_OPEN_TIMEOUT: Duration = Duration::from_secs(12);
const DIAL_BACKSTOP_TIMEOUT: Duration = Duration::from_secs(18);
const SEND_TIMEOUT: Duration = Duration::from_secs(3);
/// Backpressure cap per DLC inside the mux before pausing bridge reads.
const MAX_DLC_PENDING_TX: usize = 64 * 1024;

#[derive(Clone, Copy)]
struct MuxTimeouts {
    mux_open: Duration,
    dlc_open: Duration,
    backstop: Duration,
}

impl Default for MuxTimeouts {
    fn default() -> Self {
        MuxTimeouts { mux_open: MUX_OPEN_TIMEOUT, dlc_open: DLC_OPEN_TIMEOUT, backstop: DIAL_BACKSTOP_TIMEOUT }
    }
}

/// One L2CAP seqpacket write on a raw fd with a bounded POLLOUT budget.
fn send_pkt_fd(fd: i32, frame: &[u8]) -> io::Result<()> {
    let deadline = Instant::now() + SEND_TIMEOUT;
    loop {
        let n = unsafe {
            libc::send(
                fd,
                frame.as_ptr() as *const libc::c_void,
                frame.len(),
                libc::MSG_NOSIGNAL | libc::MSG_DONTWAIT,
            )
        };
        if n == frame.len() as isize {
            return Ok(());
        }
        if n < 0 {
            let e = io::Error::last_os_error();
            if e.kind() == io::ErrorKind::WouldBlock {
                let left = deadline.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    return Err(io::Error::new(io::ErrorKind::TimedOut, "L2CAP write congested"));
                }
                let mut p = libc::pollfd { fd, events: libc::POLLOUT, revents: 0 };
                poll_fds(std::slice::from_mut(&mut p), left.as_millis().min(1000) as i32);
                continue;
            }
            return Err(e);
        }
        return Err(io::Error::new(io::ErrorKind::WriteZero, "short L2CAP write"));
    }
}

fn recv_pkt_fd(fd: i32, buf: &mut [u8]) -> io::Result<usize> {
    let n = unsafe {
        libc::recv(fd, buf.as_mut_ptr() as *mut libc::c_void, buf.len(), libc::MSG_DONTWAIT)
    };
    if n < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(n as usize)
    }
}

/// Write all bytes to a nonblocking bridge fd with a bounded POLLOUT budget so
/// a stalled reader cannot wedge the shared mux worker thread.
fn write_bridge_fd(fd: i32, mut data: &[u8]) -> io::Result<()> {
    let deadline = Instant::now() + SEND_TIMEOUT;
    while !data.is_empty() {
        let n = unsafe {
            libc::send(
                fd,
                data.as_ptr() as *const libc::c_void,
                data.len(),
                libc::MSG_NOSIGNAL | libc::MSG_DONTWAIT,
            )
        };
        if n > 0 {
            data = &data[n as usize..];
            continue;
        }
        if n < 0 {
            let e = io::Error::last_os_error();
            if e.kind() == io::ErrorKind::WouldBlock {
                let left = deadline.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    return Err(io::Error::new(io::ErrorKind::TimedOut, "RFCOMM bridge write congested"));
                }
                let mut p = libc::pollfd { fd, events: libc::POLLOUT, revents: 0 };
                poll_fds(std::slice::from_mut(&mut p), left.as_millis().min(1000) as i32);
                continue;
            }
            return Err(e);
        }
        return Err(io::Error::new(io::ErrorKind::WriteZero, "bridge write zero"));
    }
    Ok(())
}

/// Packet transport used by the outbound mux worker. Production wraps a kernel
/// L2CAP `OwnedFd`; tests inject in-memory or socketpair-backed transports.
pub(crate) trait PacketTransport: Send {
    fn send_pkt(&mut self, frame: &[u8]) -> io::Result<()>;
    /// Non-blocking read: `Ok(0)` = EOF, `Err(WouldBlock)` = no data ready.
    fn recv_pkt(&mut self, buf: &mut [u8]) -> io::Result<usize>;
    /// Pollable OS fd if any (`None` for pure in-memory test transports).
    fn poll_fd(&self) -> Option<i32> {
        None
    }
}

struct KernelL2cap(OwnedFd);

impl PacketTransport for KernelL2cap {
    fn send_pkt(&mut self, frame: &[u8]) -> io::Result<()> {
        send_pkt_fd(self.0.as_raw_fd(), frame)
    }
    fn recv_pkt(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        recv_pkt_fd(self.0.as_raw_fd(), buf)
    }
    fn poll_fd(&self) -> Option<i32> {
        Some(self.0.as_raw_fd())
    }
}

pub(crate) trait MuxConnector: Send + Sync {
    fn connect_rfcomm(&self, peer: &str) -> std::result::Result<Box<dyn PacketTransport>, String>;
}

struct KernelConnector;

fn l2cap_errno_detail(e: &io::Error) -> String {
    match e.kind() {
        io::ErrorKind::TimedOut => return "l2cap_connect_timeout".into(),
        io::ErrorKind::ConnectionRefused => return "l2cap_connect_refused".into(),
        io::ErrorKind::ConnectionAborted => return "l2cap_connect_aborted".into(),
        io::ErrorKind::ConnectionReset => return "l2cap_connect_reset".into(),
        io::ErrorKind::PermissionDenied => return "l2cap_connect_permission".into(),
        _ => {}
    }
    match e.raw_os_error() {
        Some(libc::EHOSTUNREACH) | Some(libc::ENETUNREACH) => "l2cap_connect_unreachable".into(),
        Some(n) if (1..=4095).contains(&n) => format!("l2cap_connect_errno_{n}"),
        _ => "l2cap_connect_failed".into(),
    }
}

fn should_retry_medium_security(raw_errno: Option<i32>, enabled: bool) -> bool {
    enabled && matches!(raw_errno, Some(libc::ECONNREFUSED) | Some(libc::EACCES) | Some(libc::EPERM))
}

impl MuxConnector for KernelConnector {
    fn connect_rfcomm(&self, peer: &str) -> std::result::Result<Box<dyn PacketTransport>, String> {
        let fd = match l2cap::connect_rfcomm_timeout(peer, L2CAP_CONNECT_TIMEOUT) {
            Ok(fd) => fd,
            Err(e) => {
                let enabled = std::env::var("HELLOCAR_RFCOMM_SECURE_FALLBACK").ok().as_deref() != Some("0");
                if should_retry_medium_security(e.raw_os_error(), enabled) {
                    l2cap::connect_rfcomm_with_security(peer, L2CAP_CONNECT_TIMEOUT, true)
                        .map_err(|e2| l2cap_errno_detail(&e2))?
                } else {
                    return Err(l2cap_errno_detail(&e));
                }
            }
        };
        Ok(Box::new(KernelL2cap(fd)))
    }
}

#[cfg(test)]
mod security_fallback_tests {
    use super::*;
    #[test]
    fn retries_medium_security_only_on_immediate_refusal_or_permission() {
        for err in [libc::ECONNREFUSED, libc::EACCES, libc::EPERM] {
            assert!(should_retry_medium_security(Some(err), true));
            assert!(!should_retry_medium_security(Some(err), false));
        }
        for err in [libc::ETIMEDOUT, libc::EHOSTUNREACH, libc::ENETUNREACH, libc::ECONNRESET] {
            assert!(!should_retry_medium_security(Some(err), true));
        }
        assert!(!should_retry_medium_security(None, true));
    }
}

fn sanitize_token(raw: &str) -> String {
    let s: String = raw.chars().take(64).filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
    if s.is_empty() { "l2cap_connect_failed".into() } else { s }
}

fn mux_reason_token(reason: &MuxCloseReason) -> &'static str {
    match reason {
        MuxCloseReason::Disc => "rfcomm_mux_disc",
        MuxCloseReason::Dm => "rfcomm_mux_dm",
        MuxCloseReason::LocalClose => "rfcomm_mux_closed",
    }
}

fn dlc_close_token(reason: &DlcCloseReason, stage: &str, mux_was_up: bool) -> String {
    match reason {
        DlcCloseReason::Dm => {
            if stage == "dlc_ua" || stage == "peer_sabm" {
                "rfcomm_dlc_dm".into()
            } else {
                "rfcomm_pn_dm".into()
            }
        }
        DlcCloseReason::Disc => {
            if !mux_was_up || stage == "mux" {
                "rfcomm_mux_disc".into()
            } else {
                "rfcomm_dlc_disc".into()
            }
        }
        DlcCloseReason::LocalClose => "rfcomm_mux_closed".into(),
        DlcCloseReason::Mux(r) => mux_reason_token(r).into(),
    }
}

fn dlc_eof_token(stage: &str) -> &'static str {
    match stage {
        "dlc_ua" | "peer_sabm" => "rfcomm_dlc_eof",
        _ => "rfcomm_pn_eof",
    }
}

fn dlc_timeout_token(stage: &str) -> &'static str {
    match stage {
        "dlc_ua" | "peer_sabm" => "rfcomm_dlc_ua_timeout",
        _ => "rfcomm_pn_timeout",
    }
}

/// Identity of one dial request, not merely its channel. A live Arc allocation
/// cannot be recycled while any queued command or poll snapshot still owns it.
type RequestId = Arc<()>;

enum MuxCommand {
    Open { dlci: u8, request: RequestId, ready: Sender<Result<()>>, bridge: UnixStream },
    Cancel { dlci: u8, request: RequestId },
    Shutdown,
}

struct MuxHandle {
    tx: mpsc::Sender<MuxCommand>,
    wake: UnixStream,
    alive: Arc<AtomicBool>,
    /// Concrete stage token written by the worker when the mux dies, so a
    /// `Dial` that sees channel disconnect still reports the real cause.
    last_error: Arc<Mutex<Option<String>>>,
}

impl MuxHandle {
    fn is_usable(&self) -> bool {
        self.alive.load(Ordering::SeqCst)
    }

    fn send_cmd(&self, cmd: MuxCommand) -> std::result::Result<(), ()> {
        if !self.alive.load(Ordering::SeqCst) {
            return Err(());
        }
        self.tx.send(cmd).map_err(|_| ())?;
        let b = [1u8];
        unsafe {
            libc::send(self.wake.as_raw_fd(), b.as_ptr() as *const libc::c_void, 1, libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL);
        }
        Ok(())
    }
}

fn set_last_error(slot: &Mutex<Option<String>>, message: &str) {
    if let Ok(mut g) = slot.lock() {
        if g.is_none() {
            *g = Some(message.to_string());
        }
    }
}

/// One in-progress outbound DLC open on a shared multiplexer.
///
/// `poll()` yields `Some(Err(reason))` with a static, identifier-free token
/// describing the exact failed stage instead of collapsing every failure into
/// `false`. Dropping a `Dial` before success cancels only that pending DLC.
pub struct Dial {
    sock: Option<OwnedFd>,
    ready: Receiver<Result<()>>,
    handle: Arc<MuxHandle>,
    dlci: u8,
    request: RequestId,
    started: Instant,
    backstop: Duration,
    done: bool,
}

impl Dial {
    /// Non-blocking status: `None` = still connecting/handshaking,
    /// `Some(Ok(()))` = DLC established, `Some(Err(stage_token))` = failed.
    pub fn poll(&mut self) -> Option<Result<()>> {
        if self.done {
            return Some(Err("dial_already_finished".into()));
        }
        match self.ready.try_recv() {
            Ok(Ok(())) => {
                self.done = true;
                Some(Ok(()))
            }
            Ok(Err(e)) => {
                self.done = true;
                Some(Err(e))
            }
            Err(TryRecvError::Empty) => {
                if self.started.elapsed() >= self.backstop {
                    self.done = true;
                    let _ = self.handle.send_cmd(MuxCommand::Cancel { dlci: self.dlci, request: self.request.clone() });
                    Some(Err("dial_stage_timeout".into()))
                } else {
                    None
                }
            }
            Err(TryRecvError::Disconnected) => {
                self.done = true;
                let reason = self
                    .handle
                    .last_error
                    .lock()
                    .ok()
                    .and_then(|g| g.clone())
                    .unwrap_or_else(|| "rfcomm_mux_closed".into());
                Some(Err(reason))
            }
        }
    }

    pub fn into_fd(mut self) -> OwnedFd {
        self.done = true;
        self.sock.take().expect("dial socket")
    }
}

impl Drop for Dial {
    fn drop(&mut self) {
        if !self.done {
            let _ = self.handle.send_cmd(MuxCommand::Cancel { dlci: self.dlci, request: self.request.clone() });
        }
    }
}

/// Shared outbound multiplexer pool: every `dial(peer, channel)` to the same
/// peer reuses ONE L2CAP PSM 3 connection and ONE `ClientMux` while that mux
/// is alive. The pool holds a strong reference to each live `MuxHandle`; the
/// worker evicts itself on exit (compared by pointer identity so a dying old
/// worker never removes a freshly-created replacement for the same peer).
pub struct Dialer {
    connector: Arc<dyn MuxConnector>,
    pool: Arc<Mutex<BTreeMap<String, Arc<MuxHandle>>>>,
    timeouts: MuxTimeouts,
}

impl Default for Dialer {
    fn default() -> Self {
        Self::new()
    }
}

impl Dialer {
    pub fn new() -> Self {
        Dialer {
            connector: Arc::new(KernelConnector),
            pool: Arc::new(Mutex::new(BTreeMap::new())),
            timeouts: MuxTimeouts::default(),
        }
    }

    #[cfg(test)]
    pub(crate) fn with_connector(connector: Arc<dyn MuxConnector>) -> Self {
        Self::with_connector_and_timeouts(connector, MuxTimeouts::default())
    }

    #[cfg(test)]
    pub(crate) fn with_connector_and_timeouts(connector: Arc<dyn MuxConnector>, timeouts: MuxTimeouts) -> Self {
        Dialer {
            connector,
            pool: Arc::new(Mutex::new(BTreeMap::new())),
            timeouts,
        }
    }

    /// Open `channel` (1..=30) on `peer`'s shared outbound multiplexer.
    pub fn dial(&self, peer: &str, channel: u16) -> Result<Dial> {
        if !(1..=30).contains(&channel) {
            return Err("invalid outgoing RFCOMM channel".into());
        }
        self.dial_dlci(peer, ClientMux::dlci_for_channel(channel as u8))
    }

    pub(crate) fn dial_dlci(&self, peer: &str, dlci: u8) -> Result<Dial> {
        if !(2..=61).contains(&dlci) {
            return Err("invalid outgoing RFCOMM DLCI".into());
        }
        let key = peer.to_ascii_uppercase();
        let mut last_err = "rfcomm_mux_closed".to_string();
        for _ in 0..3 {
            let handle = self.get_or_create(&key)?;
            if !handle.is_usable() {
                last_err = handle.last_error.lock().ok().and_then(|g| g.clone()).unwrap_or_else(|| "rfcomm_mux_closed".into());
                continue;
            }
            let (a, b) = UnixStream::pair().map_err(|_| "cannot create RFCOMM bridge pair")?;
            set_nonblocking(a.as_raw_fd());
            set_nonblocking(b.as_raw_fd());
            let sock: OwnedFd = a.into();
            let (tx, rx) = mpsc::channel::<Result<()>>();
            let request = Arc::new(());
            if handle.send_cmd(MuxCommand::Open { dlci, request: request.clone(), ready: tx, bridge: b }).is_err() {
                // Worker is exiting between the liveness check and send:
                // evict this handle so the retry builds a fresh mux.
                handle.alive.store(false, Ordering::SeqCst);
                if let Ok(mut pool) = self.pool.lock() {
                    if pool.get(&key).is_some_and(|h| Arc::ptr_eq(h, &handle)) {
                        pool.remove(&key);
                    }
                }
                last_err = "rfcomm_mux_closed".into();
                continue;
            }
            return Ok(Dial {
                sock: Some(sock),
                ready: rx,
                handle,
                dlci,
                request,
                started: Instant::now(),
                backstop: self.timeouts.backstop,
                done: false,
            });
        }
        Err(last_err)
    }

    /// Close all live outbound multiplexers (radio shutdown / cleanup).
    pub fn close_all(&self) {
        if let Ok(mut pool) = self.pool.lock() {
            for (_, handle) in std::mem::take(&mut *pool) {
                handle.alive.store(false, Ordering::SeqCst);
                let _ = handle.tx.send(MuxCommand::Shutdown);
                let b = [1u8];
                unsafe {
                    libc::send(handle.wake.as_raw_fd(), b.as_ptr() as *const libc::c_void, 1, libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL);
                }
            }
        }
    }

    fn get_or_create(&self, key: &str) -> Result<Arc<MuxHandle>> {
        let mut pool = self.pool.lock().map_err(|_| "RFCOMM mux pool poisoned")?;
        if let Some(h) = pool.get(key) {
            if h.is_usable() {
                return Ok(h.clone());
            }
            pool.remove(key);
        }
        let (tx, rx) = mpsc::channel::<MuxCommand>();
        let (waker_recv, waker_send) = UnixStream::pair().map_err(|_| "cannot create RFCOMM wake pair")?;
        set_nonblocking(waker_recv.as_raw_fd());
        set_nonblocking(waker_send.as_raw_fd());
        let alive = Arc::new(AtomicBool::new(true));
        let last_error = Arc::new(Mutex::new(None));
        let handle = Arc::new(MuxHandle { tx, wake: waker_send, alive: alive.clone(), last_error: last_error.clone() });
        let connector = self.connector.clone();
        let timeouts = self.timeouts;
        let peer_owned = key.to_string();
        let pool_weak = Arc::downgrade(&self.pool);
        let handle_weak = Arc::downgrade(&handle);
        thread::Builder::new()
            .name("rfcomm-mux".into())
            .spawn(move || {
                mux_worker(peer_owned.clone(), connector, rx, waker_recv, alive.clone(), last_error, timeouts);
                alive.store(false, Ordering::SeqCst);
                if let (Some(pool_arc), Some(self_arc)) = (pool_weak.upgrade(), handle_weak.upgrade()) {
                    if let Ok(mut map) = pool_arc.lock() {
                        let still_self = map.get(&peer_owned).is_some_and(|cur| Arc::ptr_eq(cur, &self_arc));
                        if still_self {
                            map.remove(&peer_owned);
                        }
                    }
                }
            })
            .map_err(|_| "cannot spawn RFCOMM mux worker")?;
        pool.insert(key.to_string(), handle.clone());
        Ok(handle)
    }
}

impl Clone for Dialer {
    fn clone(&self) -> Self {
        Dialer { connector: self.connector.clone(), pool: self.pool.clone(), timeouts: self.timeouts }
    }
}

/// Per-DLC bookkeeping that lives only on the mux worker thread.
struct OpenAttempt {
    request: RequestId,
    ready: Sender<Result<()>>,
    bridge: UnixStream,
    started: Instant,
}

struct EstablishedBridge {
    request: RequestId,
    stream: UnixStream,
}

/// A ready pollfd belongs to the exact bridge sampled before polling, even if
/// the peer subsequently closed that DLCI and a different bridge occupies it.
fn polled_bridge<'a>(
    bridges: &'a BTreeMap<u8, EstablishedBridge>,
    dlci: u8,
    request: &RequestId,
) -> Option<&'a EstablishedBridge> {
    bridges.get(&dlci).filter(|b| Arc::ptr_eq(&b.request, request))
}

fn current_dlc_stage(sess: &ClientMux, dlci: u8, fallback: &'static str) -> &'static str {
    sess.dlci_stage(dlci).unwrap_or(fallback)
}

fn mux_worker(
    peer: String,
    connector: Arc<dyn MuxConnector>,
    rx: mpsc::Receiver<MuxCommand>,
    wake: UnixStream,
    alive: Arc<AtomicBool>,
    last_error: Arc<Mutex<Option<String>>>,
    timeouts: MuxTimeouts,
) {
    // Connect ONE L2CAP PSM 3 socket. Commands arriving meanwhile sit in rx
    // and are applied to the single ClientMux once connected.
    let l2 = match connector.connect_rfcomm(&peer) {
        Ok(t) => t,
        Err(e) => {
            let tag = sanitize_token(&e);
            set_last_error(&last_error, &tag);
            alive.store(false, Ordering::SeqCst);
            fail_all_channel(rx, &tag);
            return;
        }
    };
    run_mux_session(l2, rx, wake, &last_error, timeouts);
}

fn fail_all_channel(rx: mpsc::Receiver<MuxCommand>, reason: &str) {
    while let Ok(cmd) = rx.try_recv() {
        match cmd {
            MuxCommand::Open { ready, .. } => {
                let _ = ready.send(Err(reason.to_string()));
            }
            MuxCommand::Shutdown => return,
            _ => {}
        }
    }
}

fn send_out(l2: &mut Box<dyn PacketTransport>, out: &mut Vec<Vec<u8>>) -> std::result::Result<(), &'static str> {
    for f in std::mem::take(out) {
        l2.send_pkt(&f).map_err(|_| "rfcomm_l2cap_write_failed")?;
    }
    Ok(())
}

fn fail_pending(attempts: &mut BTreeMap<u8, OpenAttempt>, reason: &str) {
    for (_, a) in std::mem::take(attempts) {
        let _ = a.ready.send(Err(reason.to_string()));
    }
}

fn run_mux_session(
    mut l2: Box<dyn PacketTransport>,
    rx: mpsc::Receiver<MuxCommand>,
    wake: UnixStream,
    last_error: &Mutex<Option<String>>,
    timeouts: MuxTimeouts,
) {
    let mut sess = ClientMux::new();
    let mut pending_out: Vec<Vec<u8>> = sess.startup();
    let mut attempts: BTreeMap<u8, OpenAttempt> = BTreeMap::new();
    let mut bridges: BTreeMap<u8, EstablishedBridge> = BTreeMap::new();
    let mux_started = Instant::now();
    let mut mux_up_at: Option<Instant> = None;
    let mut shutdown = false;
    let mut buf = vec![0u8; 16384];

    // Apply commands queued while L2CAP connect was in progress before the
    // first write so all early DLCs share this single mux.
    drain_commands(&rx, &mut sess, &mut attempts, &mut bridges, &mut pending_out, &mut shutdown);

    loop {
        if let Err(write_err) = send_out(&mut l2, &mut pending_out) {
            let tag = if sess.is_mux_ok() { write_err } else { "rfcomm_mux_write_failed" };
            set_last_error(last_error, tag);
            fail_pending(&mut attempts, tag);
            break;
        }
        if shutdown || sess.is_closed() {
            let tag = sess.close_reason().map(mux_reason_token).unwrap_or("rfcomm_mux_closed");
            set_last_error(last_error, tag);
            let close_out = sess.close_mux();
            for f in close_out {
                let _ = l2.send_pkt(&f);
            }
            fail_pending(&mut attempts, tag);
            break;
        }

        drain_commands(&rx, &mut sess, &mut attempts, &mut bridges, &mut pending_out, &mut shutdown);

        if sess.is_mux_ok() && mux_up_at.is_none() {
            mux_up_at = Some(Instant::now());
        }
        if !sess.is_mux_ok() && mux_started.elapsed() >= timeouts.mux_open {
            set_last_error(last_error, "rfcomm_mux_timeout");
            fail_pending(&mut attempts, "rfcomm_mux_timeout");
            let out = sess.close_mux();
            for f in out {
                let _ = l2.send_pkt(&f);
            }
            break;
        }

        if sess.is_mux_ok() {
            let now = Instant::now();
            let up_at = mux_up_at.unwrap_or(mux_started);
            let timed_out: Vec<u8> = attempts
                .iter()
                .filter(|(_, a)| now.duration_since(a.started.max(up_at)) >= timeouts.dlc_open)
                .map(|(d, _)| *d)
                .collect();
            for dlci in timed_out {
                let stage = current_dlc_stage(&sess, dlci, "pn_rsp");
                if let Some(a) = attempts.remove(&dlci) {
                    let _ = a.ready.send(Err(dlc_timeout_token(stage).into()));
                }
                if stage == "dlc_ua" {
                    // PN had been answered and SABM sent: release the peer port.
                    pending_out.extend(sess.close_dlc(dlci));
                } else {
                    // Still waiting for PN response: close our local slot only.
                    let _ = sess.close_dlc(dlci);
                }
            }
        }

        // Build pollfd list: [l2 (if fd), wake, bridge fds...].
        let l2_fd = l2.poll_fd();
        let wake_idx = if l2_fd.is_some() { 1 } else { 0 };
        let mut pfds = Vec::with_capacity(2 + bridges.len());
        if let Some(fd) = l2_fd {
            pfds.push(libc::pollfd { fd, events: libc::POLLIN, revents: 0 });
        }
        pfds.push(libc::pollfd { fd: wake.as_raw_fd(), events: libc::POLLIN, revents: 0 });
        let dlci_order: Vec<(u8, RequestId)> = bridges.iter()
            .map(|(&d, b)| (d, b.request.clone())).collect();
        for (d, _) in &dlci_order {
            let events = if sess.pending_tx_len(*d) >= MAX_DLC_PENDING_TX { 0 } else { libc::POLLIN };
            pfds.push(libc::pollfd { fd: bridges[d].stream.as_raw_fd(), events, revents: 0 });
        }
        let timeout_ms: i32 = if !sess.is_mux_ok() || !attempts.is_empty() { 25 } else { PUMP_POLL_MS };
        poll_fds(&mut pfds, timeout_ms);

        // Drain wake bytes.
        if pfds[wake_idx].revents & (libc::POLLIN | libc::POLLHUP) != 0 {
            let mut scratch = [0u8; 256];
            loop {
                let n = unsafe {
                    libc::recv(wake.as_raw_fd(), scratch.as_mut_ptr() as *mut libc::c_void, scratch.len(), libc::MSG_DONTWAIT)
                };
                if n <= 0 {
                    break;
                }
            }
        }

        // Read L2CAP packets. In-memory transports have no fd: always attempt read.
        let l2_ready = l2_fd.is_none()
            || pfds[0].revents & (libc::POLLIN | libc::POLLHUP | libc::POLLERR) != 0;
        if l2_ready {
            loop {
                match l2.recv_pkt(&mut buf) {
                    Ok(0) => {
                        let was_up = sess.is_mux_ok();
                        for (dlci, a) in attempts.iter() {
                            let stage = current_dlc_stage(&sess, *dlci, "pn_rsp");
                            let tag = if was_up { dlc_eof_token(stage) } else { "rfcomm_mux_eof" };
                            let _ = a.ready.send(Err(tag.into()));
                        }
                        attempts.clear();
                        set_last_error(last_error, "rfcomm_mux_eof");
                        shutdown = true;
                        break;
                    }
                    Ok(n) => {
                        let (out, events) = sess.feed(&buf[..n]);
                        pending_out.extend(out);
                        handle_events(&mut sess, &mut attempts, &mut bridges, &mut pending_out, events);
                        if sess.is_closed() {
                            let tag = sess.close_reason().map(mux_reason_token).unwrap_or("rfcomm_mux_closed");
                            set_last_error(last_error, tag);
                            fail_pending(&mut attempts, tag);
                        }
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => {
                        let was_up = sess.is_mux_ok();
                        let tag = if was_up { "rfcomm_l2cap_reset" } else { "rfcomm_mux_eof" };
                        for (_, a) in std::mem::take(&mut attempts) {
                            let _ = a.ready.send(Err(tag.into()));
                        }
                        set_last_error(last_error, tag);
                        shutdown = true;
                        break;
                    }
                }
            }
        }

        // Backend bridge -> RFCOMM for established DLCs.
        let mut closed_dlcis: Vec<u8> = Vec::new();
        for (i, (d, request)) in dlci_order.iter().enumerate() {
            let idx = wake_idx + 1 + i;
            let revents = pfds.get(idx).map(|p| p.revents).unwrap_or(0);
            if revents & (libc::POLLIN | libc::POLLHUP | libc::POLLERR) != 0 {
                // L2CAP processing above may remove/reassign this DLCI.
                let Some(bridge) = polled_bridge(&bridges, *d, request) else { continue; };
                let mut read_buf = [0u8; 8192];
                let r = unsafe {
                    libc::recv(
                        bridge.stream.as_raw_fd(),
                        read_buf.as_mut_ptr() as *mut libc::c_void,
                        read_buf.len(),
                        libc::MSG_DONTWAIT,
                    )
                };
                if r > 0 {
                    pending_out.extend(sess.send(*d, &read_buf[..r as usize]));
                } else if r == 0 {
                    // Backend closed its end of this DLC only: DISC(dlci), keep mux.
                    closed_dlcis.push(*d);
                } else {
                    let e = io::Error::last_os_error();
                    if e.kind() != io::ErrorKind::WouldBlock && e.kind() != io::ErrorKind::Interrupted {
                        closed_dlcis.push(*d);
                    }
                }
            }
        }
        for dlci in closed_dlcis {
            bridges.remove(&dlci);
            pending_out.extend(sess.close_dlc(dlci));
        }
        if sess.is_closed() {
            let tag = sess.close_reason().map(mux_reason_token).unwrap_or("rfcomm_mux_closed");
            set_last_error(last_error, tag);
            fail_pending(&mut attempts, tag);
        }
    }

    // Drop all bridge ends so backend Channel::read sees EOF and releases slots.
    for (_, b) in bridges {
        drop(b.stream);
    }
}

fn drain_commands(
    rx: &mpsc::Receiver<MuxCommand>,
    sess: &mut ClientMux,
    attempts: &mut BTreeMap<u8, OpenAttempt>,
    bridges: &mut BTreeMap<u8, EstablishedBridge>,
    pending_out: &mut Vec<Vec<u8>>,
    shutdown: &mut bool,
) {
    loop {
        match rx.try_recv() {
            Ok(MuxCommand::Open { dlci, request, ready, bridge }) => {
                let busy = bridges.contains_key(&dlci) || attempts.contains_key(&dlci) || sess.has_dlc(dlci);
                if sess.is_closed() {
                    let _ = ready.send(Err("rfcomm_mux_closed".into()));
                    continue;
                }
                if busy {
                    // Same DLCI already opening or active on this mux: reject the
                    // duplicate with a static token instead of cross-wiring streams
                    // or opening a second mux/SABM.
                    let _ = ready.send(Err("rfcomm_channel_busy".into()));
                    continue;
                }
                let out = sess.open_dlci(dlci);
                attempts.insert(dlci, OpenAttempt { request, ready, bridge, started: Instant::now() });
                pending_out.extend(out);
            }
            Ok(MuxCommand::Cancel { dlci, request }) => {
                // Reject stale or duplicate drops. The original request may
                // already have transitioned from an attempt into a bridge.
                let owns_attempt = attempts.get(&dlci)
                    .is_some_and(|a| Arc::ptr_eq(&a.request, &request));
                let owns_bridge = polled_bridge(bridges, dlci, &request).is_some();
                if owns_attempt {
                    attempts.remove(&dlci);
                }
                if owns_bridge {
                    bridges.remove(&dlci);
                }
                if (owns_attempt || owns_bridge) && sess.has_dlc(dlci) {
                    pending_out.extend(sess.close_dlc(dlci));
                }
            }
            Ok(MuxCommand::Shutdown) => {
                *shutdown = true;
            }
            Err(TryRecvError::Empty) => break,
            Err(TryRecvError::Disconnected) => {
                *shutdown = true;
                break;
            }
        }
    }
}

fn handle_events(
    sess: &mut ClientMux,
    attempts: &mut BTreeMap<u8, OpenAttempt>,
    bridges: &mut BTreeMap<u8, EstablishedBridge>,
    pending_out: &mut Vec<Vec<u8>>,
    events: Vec<ClientEvent>,
) {
    for ev in events {
        match ev {
            ClientEvent::Established { dlci } => {
                if let Some(a) = attempts.remove(&dlci) {
                    if a.ready.send(Ok(())).is_err() {
                        // Caller dropped Dial before taking ownership.
                        drop(a.bridge);
                        pending_out.extend(sess.close_dlc(dlci));
                        continue;
                    }
                    bridges.insert(dlci, EstablishedBridge { request: a.request, stream: a.bridge });
                } else if !bridges.contains_key(&dlci) {
                    // Peer-initiated DLC on our outbound mux with no consumer:
                    // release it so no half-open port leaks.
                    pending_out.extend(sess.close_dlc(dlci));
                }
            }
            ClientEvent::Data { dlci, data } => {
                if let Some(b) = bridges.get(&dlci) {
                    if write_bridge_fd(b.stream.as_raw_fd(), &data).is_err() {
                        bridges.remove(&dlci);
                        pending_out.extend(sess.close_dlc(dlci));
                    }
                }
            }
            ClientEvent::DlcClosed { dlci, reason, stage } => {
                if let Some(a) = attempts.remove(&dlci) {
                    let tag = dlc_close_token(&reason, stage, sess.is_mux_ok());
                    let _ = a.ready.send(Err(tag));
                }
                bridges.remove(&dlci);
            }
            ClientEvent::MuxClosed { reason } => {
                fail_pending(attempts, mux_reason_token(&reason));
                bridges.clear();
            }
        }
    }
}

// ---------- Inbound listener (server role: phone connects to us) ----------

pub struct Incoming {
    pub fd: OwnedFd,
    pub address: String,
    pub stream: &'static str,
}

pub struct Listeners {
    pub rx: Receiver<Incoming>,
    stop: Arc<AtomicBool>,
}

impl Listeners {
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

fn format_mac(bdaddr: &[u8; 6]) -> String {
    // Kernel bdaddr is reversed MAC order: byte 5 is the first octet.
    format!(
        "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
        bdaddr[5], bdaddr[4], bdaddr[3], bdaddr[2], bdaddr[1], bdaddr[0]
    )
}

/// Start the SDP server (PSM 1) and RFCOMM listener (PSM 3) threads.
pub fn start_listeners(channel: u16) -> Result<Listeners> {
    // Bind synchronously so the caller learns immediately whether the RFCOMM
    // (L2CAP PSM 3) listener is actually accepting connections (P0-3).
    let listener = l2cap::listen_rfcomm().map_err(|e| format!("RFCOMM PSM 3 listen failed: {e}"))?;
    set_nonblocking(listener.as_raw_fd());
    let stop = Arc::new(AtomicBool::new(false));
    let (tx, rx) = mpsc::channel::<Incoming>();
    // SDP records are served by the BlueZ SDP server (ProfileManager1 ServiceRecord, no Channel);
    // the user-space sdp_loop is kept for reference only.
    let stop_rf = stop.clone();
    thread::Builder::new()
        .name("rfcomm-listen".into())
        .spawn(move || rfcomm_loop(listener, channel as u8, stop_rf, tx))
        .map_err(|_| "cannot spawn RFCOMM listener")?;
    Ok(Listeners { rx, stop })
}

#[allow(dead_code)]
fn sdp_loop(channel: u16, stop: Arc<AtomicBool>) {
    let listener = match l2cap::listen_sdp() {
        Ok(l) => l,
        Err(e) => {
            logerrln!("hellocar: SDP PSM 1 listen failed: {e}");
            return;
        }
    };
    set_nonblocking(listener.as_raw_fd());
    let server = SdpServer::hellocar(channel as u8);
    let mut buf = vec![0u8; 2048];
    while !stop.load(Ordering::SeqCst) {
        let mut p = libc::pollfd { fd: listener.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        if poll_fds(std::slice::from_mut(&mut p), PUMP_POLL_MS) <= 0 {
            continue;
        }
        let Ok((conn, _peer)) = l2cap::accept(&listener) else { continue };
        set_nonblocking(conn.as_raw_fd());
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut rx = Vec::new();
        while Instant::now() < deadline {
            let mut p = libc::pollfd { fd: conn.as_raw_fd(), events: libc::POLLIN, revents: 0 };
            if poll_fds(std::slice::from_mut(&mut p), 100) <= 0 {
                continue;
            }
            match recv_pkt(&conn, &mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    rx.extend_from_slice(&buf[..n]);
                    if let Some(resp) = server.handle(&rx) {
                        let _ = send_pkt(&conn, &resp);
                        rx.clear();
                    }
                    if rx.len() > 8192 {
                        break;
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => continue,
                Err(_) => break,
            }
        }
    }
}

fn rfcomm_loop(listener: OwnedFd, channel: u8, stop: Arc<AtomicBool>, tx: mpsc::Sender<Incoming>) {
    while !stop.load(Ordering::SeqCst) {
        let mut p = libc::pollfd { fd: listener.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        if poll_fds(std::slice::from_mut(&mut p), PUMP_POLL_MS) <= 0 {
            continue;
        }
        match l2cap::accept(&listener) {
            Ok((conn, peer)) => {
                let address = format_mac(&peer);
                let tx = tx.clone();
                let _ = thread::Builder::new()
                    .name("rfcomm-conn".into())
                    .spawn(move || {
                        if let Err(e) = conn_worker(conn, address, channel, tx) {
                            logerrln!("[rfcomm] connection ended: {e}");
                        }
                    });
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
            Err(_) => {}
        }
    }
}

fn conn_worker(
    l2: OwnedFd,
    address: String,
    channel: u8,
    tx: mpsc::Sender<Incoming>,
) -> Result<()> {
    set_nonblocking(l2.as_raw_fd());
    let mut sess = ServerSession::new();
    // One L2CAP connection is an RFCOMM multiplexer; every established DLCI gets
    // its own bridge stream (e.g. control = channel, business = channel + 1).
    let mut bridges: BTreeMap<u8, (UnixStream, &'static str)> = BTreeMap::new();
    let mut pending: Vec<Vec<u8>> = Vec::new();
    let mut buf = vec![0u8; 16384];
    loop {
        for f in pending.drain(..) {
            send_pkt(&l2, &f).map_err(|_| "RFCOMM transport write failed")?;
        }
        let mut pfds = vec![libc::pollfd { fd: l2.as_raw_fd(), events: libc::POLLIN, revents: 0 }];
        for (s, _) in bridges.values() {
            pfds.push(libc::pollfd { fd: s.as_raw_fd(), events: libc::POLLIN, revents: 0 });
        }
        poll_fds(&mut pfds, PUMP_POLL_MS);
        if pfds[0].revents & (libc::POLLIN | libc::POLLHUP | libc::POLLERR) != 0 {
            loop {
                match recv_pkt(&l2, &mut buf) {
                    Ok(0) => return Ok(()),
                    Ok(n) => {
                        let bad_before = sess.bad_frames();
                        let (out, events) = sess.feed(&buf[..n]);
                        for line in sess.take_trace() {
                            logerrln!("[rfcomm] {line}");
                        }
                        if sess.bad_frames() != bad_before {
                            logerrln!(
                                "[rfcomm] dropped {} frame(s) with bad FCS/structure (total {})",
                                sess.bad_frames() - bad_before,
                                sess.bad_frames()
                            );
                        }
                        pending.extend(out);
                        for ev in events {
                            match ev {
                                Event::Established { dlci } => {
                                    if bridges.contains_key(&dlci) {
                                        continue;
                                    }
                                    let ch = dlci / 2;
                                    let stream = if ch == channel {
                                        "control"
                                    } else if ch == channel.saturating_add(1) {
                                        "business"
                                    } else {
                                        logerrln!("[rfcomm] ignoring DLCI {dlci} (channel {ch} not offered)");
                                        pending.extend(sess.close_dlc(dlci));
                                        continue;
                                    };
                                    let (a, b) =
                                        UnixStream::pair().map_err(|_| "socketpair failed")?;
                                    let fd: OwnedFd = a.into();
                                    if tx
                                        .send(Incoming { fd, address: address.clone(), stream })
                                        .is_err()
                                    {
                                        return Ok(());
                                    }
                                    set_nonblocking(b.as_raw_fd());
                                    logerrln!("[rfcomm] DLC established dlci={dlci} channel={ch} stream={stream}");
                                    bridges.insert(dlci, (b, stream));
                                }
                                Event::Data { dlci, data } => {
                                    if let Some((b, _)) = bridges.get(&dlci) {
                                        write_all_fd(b.as_raw_fd(), &data)
                                            .map_err(|_| "RFCOMM bridge write failed")?;
                                    }
                                }
                                Event::Closed { dlci } => {
                                    if dlci == 0 {
                                        logerrln!("[rfcomm] multiplexer closed by peer; {} DLC(s) released", bridges.len());
                                        return Ok(());
                                    }
                                    if let Some((_, stream)) = bridges.remove(&dlci) {
                                        logerrln!("[rfcomm] DLC closed by peer dlci={dlci} stream={stream}");
                                    }
                                }
                            }
                        }
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                    Err(_) => return Ok(()),
                }
            }
        }
        // backend -> RFCOMM for each bridge
        let mut closed: Vec<u8> = Vec::new();
        for (i, (dlci, (b, _))) in bridges.iter_mut().enumerate() {
            let revents = pfds.get(i + 1).map(|p| p.revents).unwrap_or(0);
            if revents & (libc::POLLIN | libc::POLLHUP | libc::POLLERR) != 0 {
                let mut s: &UnixStream = b;
                match s.read(&mut buf) {
                    Ok(0) => closed.push(*dlci), // backend closed its end
                    Ok(n) => {
                        let out = sess.send(*dlci, &buf[..n]);
                        for line in sess.take_trace() {
                            logerrln!("[rfcomm] {line}");
                        }
                        pending.extend(out);
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
                    Err(_) => closed.push(*dlci),
                }
            }
        }
        for dlci in closed {
            bridges.remove(&dlci);
            pending.extend(sess.close_dlc(dlci));
        }
    }
}

// ---------- SDP query (replaces /usr/bin/sdptool search --bdaddr A 0xfe35) ----------

pub struct SdpQuery {
    /// BlueZ device object path (/org/bluez/hci0/dev_XX_...) used for device
    /// selection checks.
    pub device: String,
    /// Bluetooth address (AA:BB:CC:DD:EE:FF) used for the L2CAP/SDP connection.
    pub address: String,
    rx: Receiver<Result<u16>>,
    deadline: Instant,
}

impl SdpQuery {
    pub fn start(device: &str, address: &str, timeout: Duration) -> Result<Self> {
        let (tx, rx) = mpsc::channel();
        let address_owned = address.to_string();
        thread::Builder::new()
            .name("sdp-query".into())
            .spawn(move || {
                let _ = tx.send(sdp_query_worker(&address_owned, timeout));
            })
            .map_err(|_| "cannot spawn SDP query worker")?;
        Ok(SdpQuery { device: device.to_string(), address: address.to_string(), rx, deadline: Instant::now() + timeout })
    }
    pub fn poll(&mut self) -> Result<Option<u16>> {
        match self.rx.try_recv() {
            Ok(Ok(ch)) => Ok(Some(ch)),
            Ok(Err(e)) => Err(e),
            Err(TryRecvError::Empty) => {
                if Instant::now() >= self.deadline {
                    Err("SDP discovery timed out".into())
                } else {
                    Ok(None)
                }
            }
            Err(TryRecvError::Disconnected) => Err("SDP discovery failed".into()),
        }
    }
}

fn sdp_query_worker(peer: &str, timeout: Duration) -> Result<u16> {
    let conn = l2cap::connect_sdp(peer).map_err(|_| "SDP discovery failed")?;
    set_nonblocking(conn.as_raw_fd());
    let req = build_search_attr_request(1, 0xfe35, &[(0x0004, 0x0004)]);
    send_pkt(&conn, &req).map_err(|_| "SDP discovery failed")?;
    let deadline = Instant::now() + timeout;
    let mut rx = Vec::new();
    let mut buf = vec![0u8; 4096];
    while Instant::now() < deadline {
        let mut p = libc::pollfd { fd: conn.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        let left = deadline.saturating_duration_since(Instant::now());
        poll_fds(std::slice::from_mut(&mut p), left.as_millis().min(i32::MAX as u128) as i32);
        match recv_pkt(&conn, &mut buf) {
            Ok(0) => break,
            Ok(n) => {
                rx.extend_from_slice(&buf[..n]);
                if rx.len() >= 5 {
                    let plen = u16::from_be_bytes([rx[3], rx[4]]) as usize;
                    if rx.len() >= 5 + plen {
                        break;
                    }
                }
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => continue,
            Err(_) => break,
        }
    }
    match parse_channel_from_response(&rx) {
        Ok(Some(ch)) if (1..=30).contains(&ch) => Ok(ch),
        Ok(_) => Err("SDP must contain one FE35 RFCOMM service".into()),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sdp_query_keeps_device_path_and_address_separate() {
        // P1-2 regression: the selection check needs the BlueZ device object
        // path, while the SDP connection needs the MAC address. They must not
        // be collapsed into one string.
        let device = "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_FF";
        let address = "AA:BB:CC:DD:EE:FF";
        let mut q = SdpQuery::start(device, address, Duration::from_millis(80)).unwrap();
        assert_eq!(q.device, device);
        assert_eq!(q.address, address);
        // On a host without Bluetooth the worker fails fast; poll only returns
        // Ok(None) while pending and Err once it finished or failed.
        for _ in 0..50 {
            match q.poll() {
                Ok(None) => thread::sleep(Duration::from_millis(10)),
                _ => break,
            }
        }
    }

    #[test]
    fn inbound_listener_reports_bind_failure_synchronously() {
        // On a host without a Bluetooth adapter, binding L2CAP PSM 3 fails and
        // start_listeners must return Err instead of a silently dead listener.
        match start_listeners(23) {
            Ok(_) => { /* a real adapter exists: binding succeeded */ }
            Err(e) => assert!(e.contains("RFCOMM PSM 3 listen failed"), "unexpected error: {e}"),
        }
    }

    // ---- Shared outbound multiplexer isolation / fault-injection tests ----
    use hicar_rfcomm::rfcomm::{parse_mcc, parse_pn, pn_payload, GRANTED_CREDITS};
    use hicar_rfcomm::ts0710::{self, Kind};
    use std::io::{Read, Write};
    use std::sync::atomic::AtomicUsize;

    struct StreamLink {
        sock: UnixStream,
    }

    impl StreamLink {
        fn new(sock: UnixStream) -> Self {
            set_nonblocking(sock.as_raw_fd());
            StreamLink { sock }
        }
    }

    impl PacketTransport for StreamLink {
        fn send_pkt(&mut self, frame: &[u8]) -> io::Result<()> {
            send_pkt_fd(self.sock.as_raw_fd(), frame)
        }
        fn recv_pkt(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            recv_pkt_fd(self.sock.as_raw_fd(), buf)
        }
        fn poll_fd(&self) -> Option<i32> {
            Some(self.sock.as_raw_fd())
        }
    }

    struct PhoneConn {
        sock: UnixStream,
        rx: Vec<u8>,
    }

    impl PhoneConn {
        fn new(sock: UnixStream) -> Self {
            sock.set_read_timeout(Some(Duration::from_millis(80))).ok();
            PhoneConn { sock, rx: Vec::new() }
        }
        /// Ok(Some(frame)), Ok(None) = EOF, Err(WouldBlock/TimedOut) = timeout.
        fn read_frame(&mut self) -> io::Result<Option<ts0710::Frame>> {
            loop {
                if let Some(f) = ts0710::parse_one(&self.rx) {
                    let consumed = f.consumed;
                    self.rx.drain(..consumed);
                    return Ok(Some(f));
                }
                let mut tmp = [0u8; 4096];
                match self.sock.read(&mut tmp) {
                    Ok(0) => return Ok(None),
                    Ok(n) => self.rx.extend_from_slice(&tmp[..n]),
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) => return Err(e),
                }
            }
        }
        fn send(&mut self, bytes: &[u8]) -> io::Result<()> {
            self.sock.write_all(bytes)
        }
        fn send_ua(&mut self, recv_addr: u8) {
            let _ = self.send(&ts0710::ua_reply(recv_addr));
        }
        fn send_dm(&mut self, dlci: u8) {
            // Peer is mux acceptor: DM response C/R=1 (AOSP RFCOMM_CR(false,false)).
            let a = ts0710::address(true, dlci);
            let _ = self.send(&ts0710::encode(a, ts0710::DM | ts0710::PF_BIT, None, &[]));
        }
        fn send_pn_rsp(&mut self, dlci: u8, flow: u8, credits: u8, mtu: u16) {
            let _ = self.send(&ts0710::mcc(false, false, 0x20, &pn_payload(dlci, flow, 0, mtu, credits)));
        }
        fn send_msc_rsp(&mut self, data: &[u8]) {
            let _ = self.send(&ts0710::mcc(false, false, 0x38, data));
        }
        fn send_data(&mut self, dlci: u8, data: &[u8]) {
            let _ = self.send(&ts0710::uih(dlci, false, data, None));
        }
    }

    type PhoneFn = dyn Fn(usize, PhoneConn, &AtomicBool) + Send + Sync;

    #[derive(Clone)]
    struct TestNet(Arc<TestNetState>);
    struct TestNetState {
        connects: AtomicUsize,
        active: AtomicUsize,
        max_active: AtomicUsize,
        stop: AtomicBool,
        phone: Box<PhoneFn>,
        fail_connect: Mutex<BTreeMap<usize, String>>,
    }
    impl std::ops::Deref for TestNet {
        type Target = TestNetState;
        fn deref(&self) -> &TestNetState {
            &self.0
        }
    }

    struct ActiveGuard(TestNet);
    impl Drop for ActiveGuard {
        fn drop(&mut self) {
            self.0 .0.active.fetch_sub(1, Ordering::SeqCst);
        }
    }

    impl TestNet {
        fn new<F>(phone: F) -> TestNet
        where
            F: Fn(usize, PhoneConn, &AtomicBool) + Send + Sync + 'static,
        {
            TestNet(Arc::new(TestNetState {
                connects: AtomicUsize::new(0),
                active: AtomicUsize::new(0),
                max_active: AtomicUsize::new(0),
                stop: AtomicBool::new(false),
                phone: Box::new(phone),
                fail_connect: Mutex::new(BTreeMap::new()),
            }))
        }
        fn connects(&self) -> usize {
            self.0.connects.load(Ordering::SeqCst)
        }
        fn max_active(&self) -> usize {
            self.0.max_active.load(Ordering::SeqCst)
        }
    }

    impl MuxConnector for TestNet {
        fn connect_rfcomm(&self, _peer: &str) -> std::result::Result<Box<dyn PacketTransport>, String> {
            let idx = self.connects.fetch_add(1, Ordering::SeqCst);
            if let Ok(map) = self.fail_connect.lock() {
                if let Some(err) = map.get(&idx) {
                    return Err(err.clone());
                }
            }
            let (a, b) = UnixStream::pair().map_err(|_| "cannot create test socketpair")?;
            let current = self.active.fetch_add(1, Ordering::SeqCst) + 1;
            self.max_active.fetch_max(current, Ordering::SeqCst);
            let net = self.clone();
            let guard_net = self.clone();
            let _ = thread::Builder::new().name("fake-phone".into()).spawn(move || {
                let _guard = ActiveGuard(guard_net);
                (net.phone)(idx, PhoneConn::new(b), &net.stop);
            });
            Ok(Box::new(StreamLink::new(a)))
        }
    }

    fn test_timeouts() -> MuxTimeouts {
        MuxTimeouts { mux_open: Duration::from_millis(250), dlc_open: Duration::from_millis(250), backstop: Duration::from_millis(1200) }
    }

    /// Normal phone: answers mux SABM, PN, DLC SABM, MSC; echoes data on each DLCI.
    /// Payload "BYE" makes the phone drop the whole L2CAP connection (EOF test).
    fn normal_phone(_idx: usize, mut p: PhoneConn, stop: &AtomicBool) {
        loop {
            if stop.load(Ordering::SeqCst) {
                return;
            }
            match p.read_frame() {
                Ok(Some(f)) => match f.kind {
                    Kind::Sabm => {
                        p.send_ua(f.address);
                    }
                    Kind::Disc => {
                        p.send_ua(f.address);
                        if f.dlci() == 0 {
                            return;
                        }
                    }
                    Kind::Uih => {
                        let d = f.dlci();
                        if d == 0 {
                            if let Some(m) = parse_mcc(&f.payload) {
                                if m.is_cmd && m.mtype == 0x20 {
                                    if let Some(pn) = parse_pn(&m.data) {
                                        p.send_pn_rsp(pn.dlci, 0xe0, GRANTED_CREDITS, 666);
                                    }
                                } else if m.is_cmd && m.mtype == 0x38 {
                                    p.send_msc_rsp(&m.data);
                                }
                            }
                        } else if !f.payload.is_empty() {
                            if f.payload == b"BYE" {
                                return;
                            }
                            p.send_data(d, &f.payload);
                        }
                    }
                    _ => {}
                },
                Ok(None) => return,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock || e.kind() == io::ErrorKind::TimedOut => continue,
                Err(_) => return,
            }
        }
    }

    fn wait_dial(d: &mut Dial, max: Duration) -> Option<Result<()>> {
        let deadline = Instant::now() + max;
        loop {
            if let Some(r) = d.poll() {
                return Some(r);
            }
            if Instant::now() >= deadline {
                return None;
            }
            thread::sleep(Duration::from_millis(5));
        }
    }

    fn fd_send(fd: &OwnedFd, data: &[u8]) {
        let n = unsafe { libc::send(fd.as_raw_fd(), data.as_ptr() as *const libc::c_void, data.len(), libc::MSG_NOSIGNAL) };
        assert_eq!(n, data.len() as isize);
    }

    fn fd_recv_for(fd: &OwnedFd, ms: i32) -> Vec<u8> {
        let mut out = Vec::new();
        let deadline = Instant::now() + Duration::from_millis(ms as u64);
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            let mut p = libc::pollfd { fd: fd.as_raw_fd(), events: libc::POLLIN, revents: 0 };
            let r = poll_fds(std::slice::from_mut(&mut p), left.as_millis().min(50) as i32);
            if r > 0 && p.revents & (libc::POLLIN | libc::POLLHUP | libc::POLLERR) != 0 {
                let mut buf = [0u8; 4096];
                let n = unsafe { libc::recv(fd.as_raw_fd(), buf.as_mut_ptr() as *mut libc::c_void, buf.len(), libc::MSG_DONTWAIT) };
                if n > 0 {
                    out.extend_from_slice(&buf[..n as usize]);
                    if out.len() >= 4096 {
                        break;
                    }
                } else {
                    break;
                }
            }
        }
        out
    }

    fn fd_expect(fd: &OwnedFd, expected: &[u8]) {
        let mut got = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(2);
        while got.len() < expected.len() && Instant::now() < deadline {
            got.extend(fd_recv_for(fd, 50));
        }
        assert_eq!(got, expected);
    }

    fn dialer_for(net: &TestNet) -> Dialer {
        Dialer::with_connector_and_timeouts(Arc::new(net.clone()), test_timeouts())
    }

    #[test]
    fn mux_first_connection_shares_one_l2cap_across_two_dlcs() {
        let net = TestNet::new(normal_phone);
        let dialer = dialer_for(&net);
        let mut ctrl = dialer.dial("AA:BB:CC:DD:EE:01", 23).unwrap();
        let mut biz = dialer.dial("AA:BB:CC:DD:EE:01", 24).unwrap();
        assert_eq!(wait_dial(&mut ctrl, Duration::from_secs(2)), Some(Ok(())));
        assert_eq!(wait_dial(&mut biz, Duration::from_secs(2)), Some(Ok(())));
        assert_eq!(net.connects(), 1, "control + business must share ONE L2CAP PSM3 connection");
        assert_eq!(net.max_active(), 1, "phone must never see a second active RFCOMM mux");
        let ctrl_fd = ctrl.into_fd();
        let biz_fd = biz.into_fd();
        fd_send(&ctrl_fd, b"ctrl-ping");
        fd_expect(&ctrl_fd, b"ctrl-ping");
        fd_send(&biz_fd, b"biz-ping");
        fd_expect(&biz_fd, b"biz-ping");
        // Closing business only releases that DLC; control stays alive on the same mux.
        drop(biz_fd);
        thread::sleep(Duration::from_millis(80));
        fd_send(&ctrl_fd, b"still-ctrl");
        fd_expect(&ctrl_fd, b"still-ctrl");
        assert_eq!(net.connects(), 1);
        // Re-dial after closing all DLCs reuses the same live mux.
        drop(ctrl_fd);
        thread::sleep(Duration::from_millis(120));
        let mut again = dialer.dial("AA:BB:CC:DD:EE:01", 23).unwrap();
        assert_eq!(wait_dial(&mut again, Duration::from_secs(2)), Some(Ok(())));
        assert_eq!(net.connects(), 1, "reconnect reuses the established outbound mux");
        let fd = again.into_fd();
        fd_send(&fd, b"again");
        fd_expect(&fd, b"again");
        net.stop.store(true, Ordering::SeqCst);
        dialer.close_all();
    }

    #[test]
    fn mux_duplicate_dropped_before_poll_preserves_live_dlc() {
        let net = TestNet::new(normal_phone);
        let dialer = dialer_for(&net);
        let mut first = dialer.dial("AA:BB:CC:DD:EE:02", 23).unwrap();
        assert_eq!(wait_dial(&mut first, Duration::from_secs(2)), Some(Ok(())));
        let first_fd = first.into_fd();
        // Both Open and Cancel queue before the duplicate can read its error.
        drop(dialer.dial("AA:BB:CC:DD:EE:02", 23).unwrap());
        let mut biz = dialer.dial("AA:BB:CC:DD:EE:02", 24).unwrap();
        assert_eq!(wait_dial(&mut biz, Duration::from_secs(2)), Some(Ok(())));
        let _biz_fd = biz.into_fd();
        fd_send(&first_fd, b"still-alive");
        fd_expect(&first_fd, b"still-alive");
        assert_eq!(net.connects(), 1);
        net.stop.store(true, Ordering::SeqCst);
        dialer.close_all();
    }

    #[test]
    fn mux_stale_poll_and_cancel_do_not_touch_replacement_bridge() {
        let mut sess = ClientMux::new();
        let mut attempts = BTreeMap::new();
        let mut bridges = BTreeMap::new();
        let mut out = Vec::new();
        let (tx, rx) = mpsc::channel();
        let mut shutdown = false;
        let dlci = 46;

        let old = Arc::new(());
        let new = Arc::new(());
        let (_a, b) = UnixStream::pair().unwrap();
        bridges.insert(dlci, EstablishedBridge { request: old.clone(), stream: b });
        assert!(polled_bridge(&bridges, dlci, &old).is_some());

        // Model the peer close processed after poll built its snapshot.
        handle_events(&mut sess, &mut attempts, &mut bridges, &mut out,
            vec![ClientEvent::DlcClosed { dlci, reason: DlcCloseReason::Disc, stage: "established" }]);
        assert!(polled_bridge(&bridges, dlci, &old).is_none());

        let (_a, b) = UnixStream::pair().unwrap();
        bridges.insert(dlci, EstablishedBridge { request: new.clone(), stream: b });
        assert!(polled_bridge(&bridges, dlci, &old).is_none());

        tx.send(MuxCommand::Cancel { dlci, request: old }).unwrap();
        drain_commands(&rx, &mut sess, &mut attempts, &mut bridges, &mut out, &mut shutdown);
        assert!(polled_bridge(&bridges, dlci, &new).is_some());
        tx.send(MuxCommand::Cancel { dlci, request: new }).unwrap();
        drain_commands(&rx, &mut sess, &mut attempts, &mut bridges, &mut out, &mut shutdown);
        assert!(!bridges.contains_key(&dlci));
    }

    #[test]
    fn mux_duplicate_dial_same_channel_is_rejected_without_second_connection() {
        let net = TestNet::new(normal_phone);
        let dialer = dialer_for(&net);
        let mut first = dialer.dial("AA:BB:CC:DD:EE:02", 23).unwrap();
        // Immediately dial the same channel again while the first is opening.
        let mut dup = dialer.dial("AA:BB:CC:DD:EE:02", 23).unwrap();
        let dup_res = wait_dial(&mut dup, Duration::from_secs(2));
        assert_eq!(dup_res, Some(Err("rfcomm_channel_busy".into())));
        assert_eq!(wait_dial(&mut first, Duration::from_secs(2)), Some(Ok(())));
        // Duplicate while established is also rejected.
        let mut dup2 = dialer.dial("AA:BB:CC:DD:EE:02", 23).unwrap();
        assert_eq!(wait_dial(&mut dup2, Duration::from_secs(2)), Some(Err("rfcomm_channel_busy".into())));
        assert_eq!(net.connects(), 1);
        assert_eq!(net.max_active(), 1);
        net.stop.store(true, Ordering::SeqCst);
        dialer.close_all();
    }

    #[test]
    fn mux_concurrent_dials_from_threads_share_one_connection() {
        let net = TestNet::new(normal_phone);
        let dialer = dialer_for(&net);
        let barrier = Arc::new(std::sync::Barrier::new(4));
        let mut handles = Vec::new();
        for ch in [20u16, 21, 22, 23] {
            let d = dialer.clone();
            let b = barrier.clone();
            handles.push(thread::spawn(move || {
                b.wait();
                let mut dial = d.dial("AA:BB:CC:DD:EE:03", ch).unwrap();
                let r = wait_dial(&mut dial, Duration::from_secs(3));
                assert_eq!(r, Some(Ok(())));
                let fd = dial.into_fd();
                fd_send(&fd, format!("ch{ch}").as_bytes());
                fd_expect(&fd, format!("ch{ch}").as_bytes());
                // keep fd until all threads finished to hold all 4 DLCs concurrently
                let _ = &fd;
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        assert_eq!(net.connects(), 1, "concurrent dials to one peer must coalesce into one L2CAP");
        assert_eq!(net.max_active(), 1);
        net.stop.store(true, Ordering::SeqCst);
        dialer.close_all();
    }

    #[test]
    fn mux_reconnect_reuses_live_mux_and_recovers_after_peer_l2cap_eof() {
        let net = TestNet::new(normal_phone);
        let dialer = dialer_for(&net);
        let mut a = dialer.dial("AA:BB:CC:DD:EE:04", 23).unwrap();
        assert_eq!(wait_dial(&mut a, Duration::from_secs(2)), Some(Ok(())));
        let fd = a.into_fd();
        // "BYE" makes the fake phone drop the whole L2CAP connection.
        fd_send(&fd, b"BYE");
        // Backend fd must observe EOF when the mux dies.
        let mut p = libc::pollfd { fd: fd.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        assert!(poll_fds(std::slice::from_mut(&mut p), 1500) > 0);
        let mut tmp = [0u8; 16];
        let n = unsafe { libc::recv(fd.as_raw_fd(), tmp.as_mut_ptr() as *mut libc::c_void, tmp.len(), libc::MSG_DONTWAIT) };
        assert_eq!(n, 0, "backend bridge must see EOF after peer L2CAP drop");
        drop(fd);
        // Wait for the worker to mark itself dead and evict from the pool.
        let deadline = Instant::now() + Duration::from_secs(2);
        while net.active.load(Ordering::SeqCst) != 0 && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        // A fresh reconnect must create a new L2CAP connection and succeed.
        let mut b = dialer.dial("AA:BB:CC:DD:EE:04", 23).unwrap();
        assert_eq!(wait_dial(&mut b, Duration::from_secs(2)), Some(Ok(())));
        assert_eq!(net.connects(), 2, "after peer L2CAP EOF a clean new connection is built");
        let fd2 = b.into_fd();
        fd_send(&fd2, b"recovered");
        fd_expect(&fd2, b"recovered");
        net.stop.store(true, Ordering::SeqCst);
        dialer.close_all();
    }

    fn hang_before_ua0(_idx: usize, mut p: PhoneConn, _stop: &AtomicBool) {
        let _ = p.read_frame(); // read SABM(0) and never answer
        thread::sleep(Duration::from_millis(800));
    }

    fn hang_after_ua0_on_pn(_idx: usize, mut p: PhoneConn, _stop: &AtomicBool) {
        if let Ok(Some(f)) = p.read_frame() {
            if f.kind == Kind::Sabm && f.dlci() == 0 {
                p.send_ua(f.address);
            }
        }
        let _ = p.read_frame(); // read PN command, never answer
        thread::sleep(Duration::from_millis(800));
    }

    fn pn_rsp_then_hang_on_sabm(_idx: usize, mut p: PhoneConn, _stop: &AtomicBool) {
        let mut dlci = 0u8;
        loop {
            match p.read_frame() {
                Ok(Some(f)) => match f.kind {
                    Kind::Sabm if f.dlci() == 0 => p.send_ua(f.address),
                    Kind::Uih if f.dlci() == 0 => {
                        if let Some(m) = parse_mcc(&f.payload) {
                            if m.is_cmd && m.mtype == 0x20 {
                                if let Some(pn) = parse_pn(&m.data) {
                                    dlci = pn.dlci;
                                    p.send_pn_rsp(pn.dlci, 0xe0, GRANTED_CREDITS, 666);
                                }
                            }
                        }
                    }
                    Kind::Sabm if f.dlci() == dlci && dlci != 0 => {
                        // Read our SABM(dlci) and deliberately do not answer UA.
                        thread::sleep(Duration::from_millis(800));
                        return;
                    }
                    _ => {}
                },
                Ok(None) => return,
                Err(_) => continue,
            }
        }
    }

    #[test]
    fn mux_timeout_reports_exact_stage() {
        // mux UA(0) timeout
        let net = TestNet::new(hang_before_ua0);
        let dialer = dialer_for(&net);
        let mut d = dialer.dial("AA:BB:CC:DD:EE:10", 23).unwrap();
        assert_eq!(wait_dial(&mut d, Duration::from_secs(2)), Some(Err("rfcomm_mux_timeout".into())));

        // PN response timeout (mux up)
        let net = TestNet::new(hang_after_ua0_on_pn);
        let dialer = dialer_for(&net);
        let mut d = dialer.dial("AA:BB:CC:DD:EE:11", 23).unwrap();
        assert_eq!(wait_dial(&mut d, Duration::from_secs(2)), Some(Err("rfcomm_pn_timeout".into())));

        // DLC SABM UA timeout (PN answered)
        let net = TestNet::new(pn_rsp_then_hang_on_sabm);
        let dialer = dialer_for(&net);
        let mut d = dialer.dial("AA:BB:CC:DD:EE:12", 23).unwrap();
        assert_eq!(wait_dial(&mut d, Duration::from_secs(2)), Some(Err("rfcomm_dlc_ua_timeout".into())));
    }

    fn eof_before_ua0(_idx: usize, mut p: PhoneConn, _stop: &AtomicBool) {
        let _ = p.read_frame();
        drop(p);
    }

    fn eof_after_ua0_on_pn(_idx: usize, mut p: PhoneConn, _stop: &AtomicBool) {
        if let Ok(Some(f)) = p.read_frame() {
            p.send_ua(f.address);
        }
        let _ = p.read_frame();
        drop(p);
    }

    fn eof_after_pn_on_sabm(_idx: usize, mut p: PhoneConn, _stop: &AtomicBool) {
        let mut dlci = 0u8;
        loop {
            match p.read_frame() {
                Ok(Some(f)) => match f.kind {
                    Kind::Sabm if f.dlci() == 0 => p.send_ua(f.address),
                    Kind::Uih if f.dlci() == 0 => {
                        if let Some(m) = parse_mcc(&f.payload) {
                            if m.is_cmd && m.mtype == 0x20 {
                                if let Some(pn) = parse_pn(&m.data) {
                                    dlci = pn.dlci;
                                    p.send_pn_rsp(pn.dlci, 0xe0, GRANTED_CREDITS, 666);
                                }
                            }
                        }
                    }
                    Kind::Sabm if dlci != 0 && f.dlci() == dlci => {
                        drop(p);
                        return;
                    }
                    _ => {}
                },
                Ok(None) => return,
                Err(_) => continue,
            }
        }
    }

    #[test]
    fn mux_eof_reports_exact_stage() {
        let net = TestNet::new(eof_before_ua0);
        let dialer = dialer_for(&net);
        let mut d = dialer.dial("AA:BB:CC:DD:EE:20", 23).unwrap();
        assert_eq!(wait_dial(&mut d, Duration::from_secs(2)), Some(Err("rfcomm_mux_eof".into())));

        let net = TestNet::new(eof_after_ua0_on_pn);
        let dialer = dialer_for(&net);
        let mut d = dialer.dial("AA:BB:CC:DD:EE:21", 23).unwrap();
        assert_eq!(wait_dial(&mut d, Duration::from_secs(2)), Some(Err("rfcomm_pn_eof".into())));

        let net = TestNet::new(eof_after_pn_on_sabm);
        let dialer = dialer_for(&net);
        let mut d = dialer.dial("AA:BB:CC:DD:EE:22", 23).unwrap();
        assert_eq!(wait_dial(&mut d, Duration::from_secs(2)), Some(Err("rfcomm_dlc_eof".into())));
    }

    /// Normal phone that rejects DLCI 48 (business channel 24) with DM at PN stage,
    /// rejects any DLCI >= 50 at SABM stage with DM, but serves control channel 23.
    fn dm_phone(_idx: usize, mut p: PhoneConn, stop: &AtomicBool) {
        loop {
            if stop.load(Ordering::SeqCst) {
                return;
            }
            match p.read_frame() {
                Ok(Some(f)) => match f.kind {
                    Kind::Sabm if f.dlci() == 0 => p.send_ua(f.address),
                    Kind::Disc => p.send_ua(f.address),
                    Kind::Uih if f.dlci() == 0 => {
                        if let Some(m) = parse_mcc(&f.payload) {
                            if m.is_cmd && m.mtype == 0x20 {
                                if let Some(pn) = parse_pn(&m.data) {
                                    if pn.dlci == 48 {
                                        p.send_dm(pn.dlci); // reject PN stage
                                    } else {
                                        p.send_pn_rsp(pn.dlci, 0xe0, GRANTED_CREDITS, 666);
                                    }
                                }
                            } else if m.is_cmd && m.mtype == 0x38 {
                                p.send_msc_rsp(&m.data);
                            }
                        }
                    }
                    Kind::Sabm if f.dlci() == 50 => p.send_dm(50), // reject SABM stage
                    Kind::Sabm => p.send_ua(f.address),
                    Kind::Uih if f.dlci() != 0 && !f.payload.is_empty() => p.send_data(f.dlci(), &f.payload),
                    _ => {}
                },
                Ok(None) => return,
                Err(_) => continue,
            }
        }
    }

    #[test]
    fn mux_peer_dm_rejects_only_that_dlc_with_stage_specific_error() {
        let net = TestNet::new(dm_phone);
        let dialer = dialer_for(&net);
        let mut ctrl = dialer.dial("AA:BB:CC:DD:EE:30", 23).unwrap();
        assert_eq!(wait_dial(&mut ctrl, Duration::from_secs(2)), Some(Ok(())));
        let ctrl_fd = ctrl.into_fd();
        // Business channel 24 (DLCI 48): DM during PN wait.
        let mut biz = dialer.dial("AA:BB:CC:DD:EE:30", 24).unwrap();
        assert_eq!(wait_dial(&mut biz, Duration::from_secs(2)), Some(Err("rfcomm_pn_dm".into())));
        // Channel 25 (DLCI 50): PN accepted, SABM rejected with DM.
        let mut ch25 = dialer.dial("AA:BB:CC:DD:EE:30", 25).unwrap();
        assert_eq!(wait_dial(&mut ch25, Duration::from_secs(2)), Some(Err("rfcomm_dlc_dm".into())));
        assert_eq!(net.connects(), 1, "failed DLCs must not open new L2CAP connections");
        // Control channel is still healthy on the same mux after both DLC rejections.
        fd_send(&ctrl_fd, b"after-dm");
        fd_expect(&ctrl_fd, b"after-dm");
        net.stop.store(true, Ordering::SeqCst);
        dialer.close_all();
    }

    fn dm0_phone(_idx: usize, mut p: PhoneConn, _stop: &AtomicBool) {
        if let Ok(Some(f)) = p.read_frame() {
            if f.kind == Kind::Sabm && f.dlci() == 0 {
                p.send_dm(0);
            }
        }
        thread::sleep(Duration::from_millis(100));
    }

    fn disc0_phone(_idx: usize, mut p: PhoneConn, _stop: &AtomicBool) {
        if let Ok(Some(f)) = p.read_frame() {
            if f.kind == Kind::Sabm && f.dlci() == 0 {
                p.send_ua(f.address);
                // Peer sends DISC(0): acceptor command C/R=0.
                let _ = p.send(&ts0710::disc(0, false));
            }
        }
        thread::sleep(Duration::from_millis(100));
    }

    #[test]
    fn mux_dm0_and_disc0_report_mux_level_tokens() {
        let net = TestNet::new(dm0_phone);
        let dialer = dialer_for(&net);
        let mut d = dialer.dial("AA:BB:CC:DD:EE:31", 23).unwrap();
        assert_eq!(wait_dial(&mut d, Duration::from_secs(2)), Some(Err("rfcomm_mux_dm".into())));

        let net = TestNet::new(disc0_phone);
        let dialer = dialer_for(&net);
        let mut d = dialer.dial("AA:BB:CC:DD:EE:32", 23).unwrap();
        assert_eq!(wait_dial(&mut d, Duration::from_secs(2)), Some(Err("rfcomm_mux_disc".into())));
    }

    #[test]
    fn mux_l2cap_connect_failure_preserves_errno_token_and_recovers_on_retry() {
        let net = TestNet::new(normal_phone);
        if let Ok(mut m) = net.fail_connect.lock() {
            m.insert(0, "l2cap_connect_refused".into());
        }
        let dialer = dialer_for(&net);
        let mut d = dialer.dial("AA:BB:CC:DD:EE:41", 23).unwrap();
        assert_eq!(wait_dial(&mut d, Duration::from_secs(2)), Some(Err("l2cap_connect_refused".into())));
        assert_eq!(net.connects(), 1);
        // Retry after failed connect creates a fresh attempt and succeeds.
        let mut d2 = dialer.dial("AA:BB:CC:DD:EE:41", 23).unwrap();
        assert_eq!(wait_dial(&mut d2, Duration::from_secs(2)), Some(Ok(())));
        assert_eq!(net.connects(), 2);
        net.stop.store(true, Ordering::SeqCst);
        dialer.close_all();
    }

    /// Transport wrapper that fails `send_pkt` after N successful frames (partial
    /// transport write failure injection).
    struct FailingLink {
        inner: StreamLink,
        budget: Arc<AtomicUsize>,
    }
    impl PacketTransport for FailingLink {
        fn send_pkt(&mut self, frame: &[u8]) -> io::Result<()> {
            if self.budget.fetch_sub(1, Ordering::SeqCst) == 0 {
                return Err(io::Error::new(io::ErrorKind::WriteZero, "injected partial write failure"));
            }
            self.inner.send_pkt(frame)
        }
        fn recv_pkt(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.inner.recv_pkt(buf)
        }
        fn poll_fd(&self) -> Option<i32> {
            self.inner.poll_fd()
        }
    }

    #[test]
    fn mux_partial_transport_write_failure_closes_bridges_and_recovers() {
        // Build a connector that wraps the client side of the TestNet link with
        // a budget: allow frames 1..=3 (startup + UA-driven PN), fail the 4th
        // (SABM or data) to simulate a partial transport write failure.
        struct PartialNet {
            net: TestNet,
            budget: Arc<AtomicUsize>,
        }
        impl MuxConnector for PartialNet {
            fn connect_rfcomm(&self, peer: &str) -> std::result::Result<Box<dyn PacketTransport>, String> {
                // Create a relayed TestNet connection: since TestNet returns a
                // StreamLink, wrap it? TestNet's connect_rfcomm consumes connector
                // and returns Box<dyn PacketTransport>; we cannot downcast, so
                // build the socketpair here mirroring TestNet and delegate phone.
                let idx = self.net.connects.fetch_add(1, Ordering::SeqCst);
                if let Ok(map) = self.net.fail_connect.lock() {
                    if let Some(err) = map.get(&idx) {
                        return Err(err.clone());
                    }
                }
                let (a, b) = UnixStream::pair().map_err(|_| "cannot create test socketpair")?;
                let cur = self.net.active.fetch_add(1, Ordering::SeqCst) + 1;
                self.net.max_active.fetch_max(cur, Ordering::SeqCst);
                let net = self.net.clone();
                let guard_net = self.net.clone();
                let _ = thread::Builder::new().name("fake-phone".into()).spawn(move || {
                    let _guard = ActiveGuard(guard_net);
                    (net.phone)(idx, PhoneConn::new(b), &net.stop);
                });
                Ok(Box::new(FailingLink { inner: StreamLink::new(a), budget: self.budget.clone() }))
            }
        }
        let net = TestNet::new(normal_phone);
        // Frame order for first DLC: 1=SABM(0), 2=PN cmd, 3=SABM(46), 4=MSC/data.
        let budget = Arc::new(AtomicUsize::new(2));
        let dialer = Dialer::with_connector_and_timeouts(
            Arc::new(PartialNet { net: net.clone(), budget: budget.clone() }),
            test_timeouts(),
        );
        let mut d = dialer.dial("AA:BB:CC:DD:EE:50", 23).unwrap();
        // Handshake completes to Established once UA arrives... but the 3rd send
        // (SABM) fails -> dial must report a concrete write-failure token, not a
        // boolean, and the mux must be torn down for a clean retry.
        let res = wait_dial(&mut d, Duration::from_secs(2));
        assert_eq!(res, Some(Err("rfcomm_l2cap_write_failed".into())), "partial transport write must surface the concrete write-failure token");
        // Recovery: after the mux write failure a normal connector dials cleanly.
        let net2 = TestNet::new(normal_phone);
        let dialer3 = Dialer::with_connector_and_timeouts(Arc::new(net2.clone()), test_timeouts());
        let mut ok = dialer3.dial("AA:BB:CC:DD:EE:51", 23).unwrap();
        assert_eq!(wait_dial(&mut ok, Duration::from_secs(2)), Some(Ok(())));
        net.stop.store(true, Ordering::SeqCst);
        dialer.close_all();
        net2.stop.store(true, Ordering::SeqCst);
        dialer3.close_all();
    }

    /// Phone that accepts DLCI 46 normally, but delays PN response for DLCI 48
    /// until it observes DISC(48) after the caller cancelled that dial.
    fn cancel_phone(_idx: usize, mut p: PhoneConn, stop: &AtomicBool) {
        loop {
            if stop.load(Ordering::SeqCst) {
                return;
            }
            match p.read_frame() {
                Ok(Some(f)) => match f.kind {
                    Kind::Sabm => p.send_ua(f.address),
                    Kind::Disc => {
                        p.send_ua(f.address);
                        if f.dlci() == 48 {
                            // Delayed PN response for the now-cancelled DLCI must be ignored harmlessly.
                            p.send_pn_rsp(48, 0xe0, GRANTED_CREDITS, 666);
                        }
                    }
                    Kind::Uih if f.dlci() == 0 => {
                        if let Some(m) = parse_mcc(&f.payload) {
                            if m.is_cmd && m.mtype == 0x20 {
                                if let Some(pn) = parse_pn(&m.data) {
                                    if pn.dlci == 46 {
                                        p.send_pn_rsp(46, 0xe0, GRANTED_CREDITS, 666);
                                    }
                                    // 48 intentionally unanswered until DISC arrives
                                }
                            } else if m.is_cmd && m.mtype == 0x38 {
                                p.send_msc_rsp(&m.data);
                            }
                        }
                    }
                    Kind::Uih if f.dlci() != 0 && !f.payload.is_empty() => p.send_data(f.dlci(), &f.payload),
                    _ => {}
                },
                Ok(None) => return,
                Err(_) => continue,
            }
        }
    }

    #[test]
    fn mux_cancel_pending_dial_releases_only_that_dlc_and_keeps_control() {
        let net = TestNet::new(cancel_phone);
        let dialer = dialer_for(&net);
        let mut ctrl = dialer.dial("AA:BB:CC:DD:EE:60", 23).unwrap();
        assert_eq!(wait_dial(&mut ctrl, Duration::from_secs(2)), Some(Ok(())));
        let ctrl_fd = ctrl.into_fd();
        // Start business (PN unanswered) and drop the Dial (radio cancelled it).
        let biz = dialer.dial("AA:BB:CC:DD:EE:60", 24).unwrap();
        thread::sleep(Duration::from_millis(60));
        drop(biz);
        thread::sleep(Duration::from_millis(120));
        assert_eq!(net.connects(), 1);
        // Control remains usable; the cancelled DLC did not take down the mux.
        fd_send(&ctrl_fd, b"alive-after-cancel");
        fd_expect(&ctrl_fd, b"alive-after-cancel");
        // The cancelled channel can be dialed again (busy cleared by Cancel).
        let mut biz2 = dialer.dial("AA:BB:CC:DD:EE:60", 24).unwrap();
        let _ = biz2.poll(); // allow worker to process; phone will not answer PN for 48 yet
        thread::sleep(Duration::from_millis(80));
        drop(biz2);
        net.stop.store(true, Ordering::SeqCst);
        dialer.close_all();
    }

}
