use std::sync::Arc;

use tokio::sync::Mutex;

use crate::{chat::SheetsClient, media::Radarr, mpv::MPV, obs::OBS, roboductor::Config};

pub struct Conductor {
    mpv: Option<Arc<Mutex<MPV>>>,
    obs: Option<Arc<Mutex<OBS>>>,
    radarr: Option<Radarr>,
    sheets: Option<SheetsClient>,
}
impl Conductor {
    pub async fn new(config: Config) {}
}

pub struct PhaseManager {
    mode: Mode,
    phase: Phase,
    remaining_time: u64,
}

pub enum Phase {
    Waiting,
    Collecting,
    MultiPoll,
    MultiResults,
    RankedPoll,
    RankedResults,
    Download,
    Play,
}

pub enum Mode {
    Automatic,
    Manual,
}
