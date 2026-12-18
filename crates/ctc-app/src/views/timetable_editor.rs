use ctc_model::Scenario;

pub fn show(ui: &mut egui::Ui, scenario: &mut Scenario) {
    ui.heading(format!("Timetable Editor — {}", scenario.title));
    ui.separator();
    for sched in &mut scenario.schedules {
        ui.horizontal(|ui| {
            ui.label("Headcode:");
            ui.text_edit_singleline(&mut sched.headcode);
            ui.label(format!("Max speed: {:.0} km/h", sched.max_speed_mps * 3.6));
        });
    }
}