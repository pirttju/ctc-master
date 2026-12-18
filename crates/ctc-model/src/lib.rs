use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Strongly-typed IDs prevent accidentally mixing up tracks, switches, and signals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct AreaId(pub u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NodeId(pub u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct TrackId(pub u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SignalId(pub u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct TrainId(pub u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PortalId(pub u32);

/// Logical schematic 2D coordinate (independent of physical meters).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Vec2f {
    pub x: f32,
    pub y: f32,
}

impl Vec2f {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SwitchPosition {
    Normal,
    Reverse,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NodeKind {
    /// End of track / buffer stop.
    Buffer,
    /// Simple joint between two track circuits.
    Joint,
    /// Railway turnout with explicit facing/normal/reverse track connections.
    Switch {
        name: String,
        facing: TrackId,
        normal: TrackId,
        reverse: TrackId,
    },
    /// Border connecting to an adjacent dispatch area (or off-map staging).
    BoundaryPortal {
        portal_id: PortalId,
        label: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackNode {
    pub id: NodeId,
    pub schematic_pos: Vec2f,
    pub kind: NodeKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackSegment {
    pub id: TrackId,
    pub name: String,
    pub area: AreaId,
    pub node_a: NodeId,
    pub node_b: NodeId,
    /// Physical length in meters (used for train physics, independent of screen length).
    pub length_m: f32,
    /// Speed limit in m/s.
    pub max_speed_mps: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SignalAspect {
    Stop,     // Red
    Caution,  // Yellow
    Proceed,  // Green
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalDef {
    pub id: SignalId,
    pub name: String,
    pub area: AreaId,
    /// The node where this signal stands and the track it protects.
    pub at_node: NodeId,
    pub protects_track: TrackId,
    pub schematic_pos: Vec2f,
}

/// Static infrastructure layout (created/saved by the Track Editor).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Infrastructure {
    pub name: String,
    pub nodes: BTreeMap<NodeId, TrackNode>,
    pub tracks: BTreeMap<TrackId, TrackSegment>,
    pub signals: BTreeMap<SignalId, SignalDef>,
}

/// Scenario & train timetable definition (created/saved by the Timetable Editor).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainSchedule {
    pub headcode: String,
    pub spawn_track: TrackId,
    pub start_time_secs: f64,
    pub max_speed_mps: f32,
    pub stops: Vec<TimetableStop>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimetableStop {
    pub station_name: String,
    pub track_id: TrackId,
    pub arrival_secs: f64,
    pub departure_secs: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Scenario {
    pub title: String,
    pub start_clock_secs: f64,
    pub schedules: Vec<TrainSchedule>,
}