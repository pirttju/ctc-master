use ctc_model::Infrastructure;

pub fn show(ui: &mut egui::Ui, infra: &mut Infrastructure) {
    ui.heading(format!("Track Editor — {}", infra.name));
    ui.label("Tip: Reuse ctc_board's Camera2D + Painter here with a snapped grid & placement tools.");
    ui.separator();
    ui.label(format!(
        "Nodes: {} | Tracks: {} | Signals: {}",
        infra.nodes.len(),
        infra.tracks.len(),
        infra.signals.len()
    ));
}