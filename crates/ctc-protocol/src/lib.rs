use ctc_model::{AreaId, PortalId, TrainId};
use ctc_sim::{SimCommand, SimEvent, Simulation};
use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ClientMessage {
    Hello {
        protocol_version: u32,
        player_name: String,
        requested_areas: Vec<AreaId>,
    },
    Command(SimCommand),
    OfferTrainHandoff {
        portal: PortalId,
        train: TrainId,
    },
    AcceptTrainHandoff {
        portal: PortalId,
        train: TrainId,
    },
    Chat {
        channel_area: Option<AreaId>,
        text: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ServerMessage {
    Welcome {
        assigned_areas: Vec<AreaId>,
        full_snapshot: Simulation,
    },
    Events {
        clock_secs: f64,
        events: Vec<SimEvent>,
    },
    /// Periodic or on-change state sync for train positions.
    StateSync(Simulation),
    Error(String),
}