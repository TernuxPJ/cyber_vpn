use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VpnState {
    Disconnected,
    Connecting,
    Connected,
    Disconnecting,
}

pub enum EngineEvent {
    HandshakeStep(&'static str),
    TunnelEstablished(u64),
    TunnelClosed(u64),
}

pub struct VpnController {
    pub state: VpnState,
    pub status_detail: &'static str,
    session_id: u64,
    tx: Sender<EngineEvent>,
    rx: Receiver<EngineEvent>,
}

impl VpnController {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            state: VpnState::Disconnected,
            status_detail: "TRAFFIC UNENCRYPTED - CLICK TO ARM",
            session_id: 0,
            tx,
            rx,
        }
    }

    pub fn start_connection(&mut self) {
        self.session_id = self.session_id.wrapping_add(1);
        let current_session = self.session_id;
        self.state = VpnState::Connecting;
        self.status_detail = "INITIALIZING INTERFACE...";

        let tx = self.tx.clone();
        thread::spawn(move || {
            let _ = tx.send(EngineEvent::HandshakeStep("PERFORMING HANDSHAKE..."));
            thread::sleep(Duration::from_millis(900));

            let _ = tx.send(EngineEvent::HandshakeStep("EXCHANGING QUANTUM KEYS..."));
            thread::sleep(Duration::from_millis(900));

            let _ = tx.send(EngineEvent::HandshakeStep("LOCKING WIREGUARD TUNNEL..."));
            thread::sleep(Duration::from_millis(900));

            let _ = tx.send(EngineEvent::TunnelEstablished(current_session));
        });
    }

    pub fn start_disconnect(&mut self) {
        self.session_id = self.session_id.wrapping_add(1);
        let current_session = self.session_id;
        self.state = VpnState::Disconnecting;
        self.status_detail = "CLOSING SECURE INTERFACE...";

        let tx = self.tx.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(750));
            let _ = tx.send(EngineEvent::TunnelClosed(current_session));
        });
    }

    pub fn poll(&mut self) -> Option<VpnState> {
        let mut transitioned = None;
        while let Ok(event) = self.rx.try_recv() {
            match event {
                EngineEvent::HandshakeStep(msg) => {
                    if self.state == VpnState::Connecting {
                        self.status_detail = msg;
                    }
                }
                EngineEvent::TunnelEstablished(id) if id == self.session_id => {
                    self.state = VpnState::Connected;
                    self.status_detail = "AES-256-GCM TUNNEL ACTIVE";
                    transitioned = Some(VpnState::Connected);
                }
                EngineEvent::TunnelClosed(id) if id == self.session_id => {
                    self.state = VpnState::Disconnected;
                    self.status_detail = "TRAFFIC UNENCRYPTED - CLICK TO ARM";
                    transitioned = Some(VpnState::Disconnected);
                }
                _ => {}
            }
        }
        transitioned
    }
}
