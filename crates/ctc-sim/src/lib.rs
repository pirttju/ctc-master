use ctc_model::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// All player actions are expressed as commands (identical for local & multiplayer).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SimCommand {
    ThrowSwitch {
        node_id: NodeId,
        target: SwitchPosition,
    },
    SetSignalAspect {
        signal_id: SignalId,
        aspect: SignalAspect,
    },
    // Future: SetRoute { entry: SignalId, exit: SignalId }, CancelRoute { ... },
    //         OfferHandoff { portal: PortalId, train: TrainId }, AcceptHandoff { ... }
}

/// Discrete events emitted by the simulation for UI logs, audio cues, and network deltas.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SimEvent {
    SwitchMoved { node_id: NodeId, position: SwitchPosition },
    SignalChanged { signal_id: SignalId, aspect: SignalAspect },
    CommandRejected { reason: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainState {
    pub id: TrainId,
    pub headcode: String,
    pub current_track: TrackId,
    /// Progress along `current_track` from `node_a` (0.0) toward `node_b` (length_m).
    pub pos_m: f32,
    pub speed_mps: f32,
    pub max_speed_mps: f32,
    pub moving_a_to_b: bool,
}

/// Complete dynamic simulation state (easily snapshotted for multiplayer joins/saves).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Simulation {
    pub infra: Infrastructure,
    pub scenario: Scenario,
    pub clock_secs: f64,
    pub switch_states: BTreeMap<NodeId, SwitchPosition>,
    pub signal_aspects: BTreeMap<SignalId, SignalAspect>,
    pub trains: BTreeMap<TrainId, TrainState>,
}

impl Simulation {
    pub fn new(infra: Infrastructure, scenario: Scenario) -> Self {
        let mut switch_states = BTreeMap::new();
        for (id, node) in &infra.nodes {
            if matches!(node.kind, NodeKind::Switch { .. }) {
                switch_states.insert(*id, SwitchPosition::Normal);
            }
        }

        let mut signal_aspects = BTreeMap::new();
        for id in infra.signals.keys() {
            signal_aspects.insert(*id, SignalAspect::Stop);
        }

        Self {
            clock_secs: scenario.start_clock_secs,
            infra,
            scenario,
            switch_states,
            signal_aspects,
            trains: BTreeMap::new(),
        }
    }

    /// Demo layout: Mainline splitting into a passing loop via a turnout.
    pub fn demo() -> Self {
        let area = AreaId(1);
        let mut infra = Infrastructure {
            name: "Helsinki North — Demo Junction".into(),
            ..Default::default()
        };

        // Nodes
        infra.nodes.insert(NodeId(1), TrackNode {
            id: NodeId(1),
            schematic_pos: Vec2f::new(-300.0, 0.0),
            kind: NodeKind::BoundaryPortal { portal_id: PortalId(1), label: "WEST".into() },
        });
        infra.nodes.insert(NodeId(2), TrackNode {
            id: NodeId(2),
            schematic_pos: Vec2f::new(-80.0, 0.0),
            kind: NodeKind::Switch {
                name: "W101".into(),
                facing: TrackId(1),
                normal: TrackId(2),
                reverse: TrackId(3),
            },
        });
        infra.nodes.insert(NodeId(3), TrackNode {
            id: NodeId(3),
            schematic_pos: Vec2f::new(260.0, 0.0),
            kind: NodeKind::BoundaryPortal { portal_id: PortalId(2), label: "EAST MAIN".into() },
        });
        infra.nodes.insert(NodeId(4), TrackNode {
            id: NodeId(4),
            schematic_pos: Vec2f::new(260.0, 80.0),
            kind: NodeKind::Buffer,
        });

        // Tracks
        infra.tracks.insert(TrackId(1), TrackSegment {
            id: TrackId(1), name: "T101 (Approach)".into(), area,
            node_a: NodeId(1), node_b: NodeId(2), length_m: 1200.0, max_speed_mps: 33.3,
        });
        infra.tracks.insert(TrackId(2), TrackSegment {
            id: TrackId(2), name: "T102 (Main)".into(), area,
            node_a: NodeId(2), node_b: NodeId(3), length_m: 1500.0, max_speed_mps: 33.3,
        });
        infra.tracks.insert(TrackId(3), TrackSegment {
            id: TrackId(3), name: "T103 (Siding)".into(), area,
            node_a: NodeId(2), node_b: NodeId(4), length_m: 800.0, max_speed_mps: 16.6,
        });

        // Home Signal protecting the turnout
        infra.signals.insert(SignalId(1), SignalDef {
            id: SignalId(1),
            name: "S101".into(),
            area,
            at_node: NodeId(2),
            protects_track: TrackId(1),
            schematic_pos: Vec2f::new(-110.0, -24.0),
        });

        let scenario = Scenario {
            title: "Morning Commuter".into(),
            start_clock_secs: 8.0 * 3600.0,
            schedules: vec![TrainSchedule {
                headcode: "IC 45".into(),
                spawn_track: TrackId(1),
                start_time_secs: 8.0 * 3600.0,
                max_speed_mps: 30.0,
                stops: vec![],
            }],
        };

        let mut sim = Self::new(infra, scenario);
        sim.trains.insert(TrainId(1), TrainState {
            id: TrainId(1),
            headcode: "IC 45".into(),
            current_track: TrackId(1),
            pos_m: 100.0,
            speed_mps: 25.0,
            max_speed_mps: 30.0,
            moving_a_to_b: true,
        });
        sim
    }

    pub fn is_track_occupied(&self, track_id: TrackId) -> bool {
        self.trains.values().any(|t| t.current_track == track_id)
    }

    pub fn apply_command(&mut self, cmd: SimCommand) -> Vec<SimEvent> {
        match cmd {
            SimCommand::ThrowSwitch { node_id, target } => {
                // Interlocking safety rule: forbid throwing a switch if its protecting signal is clear
                let locked_by_signal = self.infra.signals.values().any(|sig| {
                    sig.at_node == node_id
                        && self.signal_aspects.get(&sig.id) != Some(&SignalAspect::Stop)
                });
                if locked_by_signal {
                    return vec![SimEvent::CommandRejected {
                        reason: "Switch is route-locked by a cleared signal.".into(),
                    }];
                }

                if let Some(pos) = self.switch_states.get_mut(&node_id) {
                    *pos = target;
                    vec![SimEvent::SwitchMoved { node_id, position: target }]
                } else {
                    vec![SimEvent::CommandRejected { reason: "Unknown switch.".into() }]
                }
            }
            SimCommand::SetSignalAspect { signal_id, aspect } => {
                if let Some(slot) = self.signal_aspects.get_mut(&signal_id) {
                    *slot = aspect;
                    vec![SimEvent::SignalChanged { signal_id, aspect }]
                } else {
                    vec![SimEvent::CommandRejected { reason: "Unknown signal.".into() }]
                }
            }
        }
    }

    /// Fixed-timestep deterministic update.
    pub fn step(&mut self, dt_secs: f32) {
        self.clock_secs += dt_secs as f64;

        let train_ids: Vec<TrainId> = self.trains.keys().copied().collect();
        for tid in train_ids {
            let Some(train) = self.trains.get(&tid).cloned() else { continue };
            let Some(track) = self.infra.tracks.get(&train.current_track) else { continue };

            // Check if a red signal stands at the end of this track
            let stop_ahead = self.infra.signals.values().any(|sig| {
                sig.protects_track == train.current_track
                    && self.signal_aspects.get(&sig.id) == Some(&SignalAspect::Stop)
            });

            let target_speed = if stop_ahead && (track.length_m - train.pos_m) < 250.0 {
                0.0
            } else {
                train.max_speed_mps.min(track.max_speed_mps)
            };

            // Simple kinematic acceleration/braking
            let accel = if target_speed > train.speed_mps { 1.2 } else { -2.5 };
            let mut new_speed = (train.speed_mps + accel * dt_secs).clamp(0.0, train.max_speed_mps);
            let mut new_pos = train.pos_m + new_speed * dt_secs;
            let mut new_track = train.current_track;

            // Handle track transition at node_b
            if new_pos >= track.length_m {
                if stop_ahead {
                    new_pos = track.length_m - 1.0;
                    new_speed = 0.0;
                } else if let Some(node) = self.infra.nodes.get(&track.node_b) {
                    match &node.kind {
                        NodeKind::Switch { normal, reverse, .. } => {
                            let sw = self.switch_states.get(&node.id).copied().unwrap_or(SwitchPosition::Normal);
                            new_track = match sw {
                                SwitchPosition::Normal => *normal,
                                SwitchPosition::Reverse => *reverse,
                            };
                            new_pos = 0.0;
                            // Drop protecting signal back to Stop as train passes
                            for sig in self.infra.signals.values() {
                                if sig.at_node == node.id {
                                    self.signal_aspects.insert(sig.id, SignalAspect::Stop);
                                }
                            }
                        }
                        NodeKind::BoundaryPortal { .. } | NodeKind::Buffer => {
                            // Loop demo train back to start so you can play continuously
                            new_track = TrackId(1);
                            new_pos = 0.0;
                        }
                        NodeKind::Joint => {}
                    }
                }
            }

            if let Some(t) = self.trains.get_mut(&tid) {
                t.current_track = new_track;
                t.pos_m = new_pos;
                t.speed_mps = new_speed;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_cannot_move_while_protecting_signal_is_clear() {
        let mut sim = Simulation::demo();

        // Clear signal S101
        sim.apply_command(SimCommand::SetSignalAspect {
            signal_id: SignalId(1),
            aspect: SignalAspect::Proceed,
        });

        // Attempt to throw W101 while S101 is Proceed -> must be rejected
        let events = sim.apply_command(SimCommand::ThrowSwitch {
            node_id: NodeId(2),
            target: SwitchPosition::Reverse,
        });

        assert!(matches!(events.as_slice(), [SimEvent::CommandRejected { .. }]));
        assert_eq!(sim.switch_states[&NodeId(2)], SwitchPosition::Normal);
    }

    #[test]
    fn train_stops_before_red_signal() {
        let mut sim = Simulation::demo();

        // Simulate 120 seconds with S101 kept at Stop
        for _ in 0..1200 {
            sim.step(0.1);
        }

        let train = &sim.trains[&TrainId(1)];
        assert_eq!(train.current_track, TrackId(1));
        assert!(train.speed_mps < 0.01, "Train should have stopped at red signal");
    }
}