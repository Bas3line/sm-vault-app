mod crypto;
mod storage;
mod ui;

fn main() -> Result<(), eframe::Error> {
    eframe::run_native(
        "Secrets Vault Pro",
        eframe::NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default()
                .with_inner_size([1400.0, 900.0])
                .with_min_inner_size([1000.0, 700.0]),
            ..Default::default()
        },
        Box::new(|cc| Box::new(ui::SecretsApp::new(cc))),
    )
}
