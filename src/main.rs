#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]

mod api;
mod app;
mod models;
mod storage;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Weather Dashboard",
        options,
        Box::new(|_| Ok(Box::new(app::WeatherApp::new()))),
    )
}