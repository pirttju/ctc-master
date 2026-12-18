use ctc_model::*;
use ctc_sim::{SimCommand, Simulation};
use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};

pub struct Camera2D {
    pub pan: Vec2,
    pub zoom: f32,
}

impl Default for Camera2D {
    fn default() -> Self {
        Self { pan: Vec2::ZERO, zoom: 1.4 }
    }
}

impl Camera2D {
    fn world_to_screen(&self, rect: Rect, world: Vec2f) -> Pos2 {
        rect.center() + self.pan + Vec2::new(world.x, world.y) * self.zoom
    }
}

/// Renders the interactive vector CTC schematic and returns a command if the user clicks a device.
pub fn show(ui: &mut egui::Ui, sim: &Simulation, cam: &mut Camera2D) -> Option<SimCommand> {
    let available = ui.available_rect_before_wrap();
    let response = ui.allocate_rect(available, Sense::click_and_drag());

    // Pan with drag; zoom with scroll wheel or tablet pinch gesture
    if response.dragged() {
        cam.pan += response.drag_delta();
    }
    if response.hovered() {
        let zoom_factor = ui.input(|i| i.zoom_delta());
        if (zoom_factor - 1.0).abs() > 0.001 {
            cam.zoom = (cam.zoom * zoom_factor).clamp(0.3, 6.0);
        }
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll.abs() > 0.1 {
            cam.zoom = (cam.zoom * (1.0 + scroll * 0.002)).clamp(0.3, 6.0);
        }
    }

    let painter = ui.painter_at(available);
    painter.rect_filled(available, 0.0, Color32::from_rgb(14, 18, 22));

    let click_pos = if response.clicked() { response.interact_pointer_pos() } else { None };
    let mut issued_cmd = None;

    // 1. Draw track circuits
    for track in sim.infra.tracks.values() {
        let (Some(na), Some(nb)) = (sim.infra.nodes.get(&track.node_a), sim.infra.nodes.get(&track.node_b)) else {
            continue;
        };
        let p1 = cam.world_to_screen(available, na.schematic_pos);
        let p2 = cam.world_to_screen(available, nb.schematic_pos);

        let occupied = sim.is_track_occupied(track.id);
        let color = if occupied {
            Color32::from_rgb(235, 65, 65) // Red = track circuit occupied
        } else {
            Color32::from_rgb(140, 155, 165) // Neutral grey = free
        };

        painter.line_segment([p1, p2], Stroke::new(4.0 * cam.zoom.sqrt(), color));

        let mid = p1.lerp(p2, 0.5) + Vec2::new(0.0, 14.0);
        painter.text(mid, Align2::CENTER_TOP, &track.name, FontId::monospace(11.0), Color32::GRAY);
    }

    // 2. Draw switches (clickable) and boundary portals
    for node in sim.infra.nodes.values() {
        let pos = cam.world_to_screen(available, node.schematic_pos);
        match &node.kind {
            NodeKind::Switch { name, .. } => {
                let sw_pos = sim.switch_states.get(&node.id).copied().unwrap_or(SwitchPosition::Normal);
                let col = match sw_pos {
                    SwitchPosition::Normal => Color32::from_rgb(80, 190, 255),
                    SwitchPosition::Reverse => Color32::from_rgb(255, 185, 60),
                };
                let radius = 9.0;
                painter.circle_filled(pos, radius, col);
                painter.text(
                    pos + Vec2::new(0.0, -16.0),
                    Align2::CENTER_BOTTOM,
                    format!("{name} ({:?})", sw_pos),
                    FontId::monospace(11.0),
                    col,
                );

                // Generous hit radius for desktop & tablet touch accuracy
                if let Some(cp) = click_pos && cp.distance(pos) <= 18.0 {
                    let next = match sw_pos {
                        SwitchPosition::Normal => SwitchPosition::Reverse,
                        SwitchPosition::Reverse => SwitchPosition::Normal,
                    };
                    issued_cmd = Some(SimCommand::ThrowSwitch { node_id: node.id, target: next });
                }
            }
            NodeKind::BoundaryPortal { label, .. } => {
                painter.text(
                    pos + Vec2::new(0.0, -14.0),
                    Align2::CENTER_BOTTOM,
                    format!("[{label}]"),
                    FontId::monospace(11.0),
                    Color32::LIGHT_YELLOW,
                );
            }
            _ => {}
        }
    }

    // 3. Draw signals (clickable)
    for sig in sim.infra.signals.values() {
        let pos = cam.world_to_screen(available, sig.schematic_pos);
        let aspect = sim.signal_aspects.get(&sig.id).copied().unwrap_or(SignalAspect::Stop);
        let col = match aspect {
            SignalAspect::Stop => Color32::from_rgb(230, 45, 45),
            SignalAspect::Caution => Color32::from_rgb(245, 200, 40),
            SignalAspect::Proceed => Color32::from_rgb(50, 220, 90),
        };

        painter.circle_filled(pos, 8.0, col);
        painter.circle_stroke(pos, 9.0, Stroke::new(1.5, Color32::WHITE));
        painter.text(
            pos + Vec2::new(0.0, -14.0),
            Align2::CENTER_BOTTOM,
            &sig.name,
            FontId::monospace(11.0),
            Color32::WHITE,
        );

        if let Some(cp) = click_pos && cp.distance(pos) <= 18.0 {
            let next = match aspect {
                SignalAspect::Stop => SignalAspect::Proceed,
                _ => SignalAspect::Stop,
            };
            issued_cmd = Some(SimCommand::SetSignalAspect { signal_id: sig.id, aspect: next });
        }
    }

    // 4. Draw train headcode markers interpolated along occupied track
    for train in sim.trains.values() {
        let Some(track) = sim.infra.tracks.get(&train.current_track) else { continue };
        let (Some(na), Some(nb)) = (sim.infra.nodes.get(&track.node_a), sim.infra.nodes.get(&track.node_b)) else {
            continue;
        };
        let t = (train.pos_m / track.length_m).clamp(0.0, 1.0);
        let p1 = cam.world_to_screen(available, na.schematic_pos);
        let p2 = cam.world_to_screen(available, nb.schematic_pos);
        let pos = p1.lerp(p2, t);

        let badge = Rect::from_center_size(pos + Vec2::new(0.0, -18.0), Vec2::new(56.0, 20.0));
        painter.rect_filled(badge, 3.0, Color32::from_rgb(200, 35, 35));
        painter.text(badge.center(), Align2::CENTER_CENTER, &train.headcode, FontId::monospace(12.0), Color32::WHITE);
    }

    issued_cmd
}