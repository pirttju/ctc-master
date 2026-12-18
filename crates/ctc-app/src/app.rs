use crate::views;
use ctc_sim::{SimCommand, SimEvent, Simulation};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    CtcDispatch,
    TrackEditor,
    TimetableEditor,
}

pub struct CtcApp {
    pub mode: AppMode,
    pub sim: Simulation,
    pub paused: bool,
    pub speed_multiplier: f32,
    pub last_tick: Instant,
    pub event_log: Vec<String>,
    pub ctc_camera: views::ctc_board::Camera2D,
}

impl CtcApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Real CTC boards use high-contrast dark themes to reduce eye strain
        cc.egui_ctx.set_visuals(egui::Visuals::dark());

        Self {
            mode: AppMode::CtcDispatch,
            sim: Simulation::demo(),
            paused: false,
            speed_multiplier: 1.0,
            last_tick: Instant::now(),
            event_log: vec!["Session started. Click S101 to clear signal, W101 to throw switch.".into()],
            ctc_camera: views::ctc_board::Camera2D::default(),
        }
    }

    pub fn dispatch_command(&mut self, cmd: SimCommand) {
        for ev in self.sim.apply_command(cmd) {
            let msg = match ev {
                SimEvent::SwitchMoved { node_id, position } => {
                    format!("Switch #{} -> {:?}", node_id.0, position)
                }
                SimEvent::SignalChanged { signal_id, aspect } => {
                    format!("Signal #{} -> {:?}", signal_id.0, aspect)
                }
                SimEvent::CommandRejected { reason } => format!("REJECTED: {reason}"),
            };
            self.event_log.push(msg);
        }
    }

    fn format_clock(&self) -> String {
        let total = self.sim.clock_secs as u64;
        let h = (total / 3600) % 24;
        let m = (total / 60) % 60;
        let s = total % 60;
        format!("{h:02}:{m:02}:{s:02}")
    }
}

impl eframe::App for CtcApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Advance local simulation when in dispatch mode
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f32().min(0.1);
        self.last_tick = now;

        if self.mode == AppMode::CtcDispatch && !self.paused {
            self.sim.step(dt * self.speed_multiplier);
            ui.ctx().request_repaint_after(Duration::from_millis(33)); // ~30 Hz sim refresh
        }

        // Top toolbar
        egui::Panel::top("top_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.mode, AppMode::CtcDispatch, "CTC Board");
                ui.selectable_value(&mut self.mode, AppMode::TrackEditor, "Track Editor");
                ui.selectable_value(&mut self.mode, AppMode::TimetableEditor, "Timetable Editor");

                ui.separator();
                ui.monospace(format!("CLOCK: {}", self.format_clock()));

                if self.mode == AppMode::CtcDispatch {
                    ui.separator();
                    if ui.button(if self.paused { "▶ Resume" } else { "⏸ Pause" }).clicked() {
                        self.paused = !self.paused;
                    }
                    ui.selectable_value(&mut self.speed_multiplier, 1.0, "1x");
                    ui.selectable_value(&mut self.speed_multiplier, 5.0, "5x");
                    ui.selectable_value(&mut self.speed_multiplier, 15.0, "15x");
                }
            });
        });

        // Right inspector / dispatcher log panel
        egui::Panel::right("right_panel")
            .default_size(280.0)
            .resizable(true)
            .show(ui, |ui| {
                ui.heading("Trains");
                for train in self.sim.trains.values() {
                    ui.group(|ui| {
                        ui.strong(&train.headcode);
                        ui.label(format!(
                            "Track #{}, {:.0} m | {:.0} km/h",
                            train.current_track.0,
                            train.pos_m,
                            train.speed_mps * 3.6
                        ));
                    });
                }

                ui.separator();
                ui.heading("Dispatcher Log");
                egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                    for line in &self.event_log {
                        ui.monospace(line);
                    }
                });
            });

        // Main central workspace
        egui::CentralPanel::default().show(ui, |ui| match self.mode {
            AppMode::CtcDispatch => {
                if let Some(cmd) = views::ctc_board::show(ui, &self.sim, &mut self.ctc_camera) {
                    self.dispatch_command(cmd);
                }
            }
            AppMode::TrackEditor => views::track_editor::show(ui, &mut self.sim.infra),
            AppMode::TimetableEditor => views::timetable_editor::show(ui, &mut self.sim.scenario),
        });
    }
}