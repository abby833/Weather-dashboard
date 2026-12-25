use eframe::egui;

use crate::api;
use crate::models::{Location, WeatherReport};

#[derive(Default)]
pub struct WeatherApp {
    city_input: String,
    search_results: Vec<Location>,
    report: Option<WeatherReport>,
    error_message: Option<String>,
}

impl WeatherApp {
    pub fn new() -> Self {
        Self::default()
    }

    fn search_city(&mut self) {
        match api::search_locations(&self.city_input) {
            Ok(locations) => {
                self.error_message = None;
                if locations.len() == 1 {
                    if let Some(loc) = locations.into_iter().next() {
                        self.search_results.clear();
                        self.select_location(loc);
                    }
                } else {
                    self.search_results = locations;
                }
            }
            Err(err) => {
                self.search_results.clear();
                self.error_message = Some(format!("{err}"));
            }
        }
    }

    fn select_location(&mut self, location: Location) {
        match api::fetch_weather_for_location(location) {
            Ok(report) => {
                self.report = Some(report);
                self.error_message = None;
            }
            Err(err) => {
                self.error_message = Some(format!("{err}"));
            }
        }
    }
}

fn weather_description(code: i32) -> &'static str {
    match code {
        0 => "Clear sky",
        1..=3 => "Partly cloudy",
        45 | 48 => "Fog",
        51..=57 => "Drizzle",
        61..=67 => "Rain",
        71..=77 => "Snow",
        80..=82 => "Rain showers",
        85 | 86 => "Snow showers",
        95..=99 => "Thunderstorm",
        _ => "Unknown",
    }
}

impl eframe::App for WeatherApp {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Weather Dashboard");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("City:");
                let response = ui.text_edit_singleline(&mut self.city_input);
                let enter_pressed =
                    response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                if ui.button("Search").clicked() || enter_pressed {
                    self.search_city();
                }
            });

            if let Some(err) = &self.error_message {
                ui.add_space(8.0);
                ui.colored_label(egui::Color32::RED, err);
            }

            if !self.search_results.is_empty() {
                ui.add_space(8.0);
                ui.strong("Select a location:");
                let mut chosen: Option<Location> = None;

                for loc in &self.search_results {
                    if ui.button(&loc.name).clicked() {
                        chosen = Some(loc.clone());
                    }
                }

                if let Some(loc) = chosen {
                    self.search_results.clear();
                    self.select_location(loc);
                }
            }

            if let Some(report) = &self.report {
                ui.add_space(12.0);
                ui.heading(&report.location.name);
                ui.label(format!(
                    "Coordinates: {:.2}, {:.2}",
                    report.location.latitude, report.location.longitude
                ));

                ui.add_space(8.0);
                ui.group(|ui| {
                    ui.strong("Current Weather");
                    ui.label(format!(
                        "Condition: {}",
                        weather_description(report.current.weather_code)
                    ));
                    ui.label(format!("Temperature: {:.1} °C", report.current.temperature));
                    ui.label(format!("Humidity: {:.0}%", report.current.humidity));
                    ui.label(format!("Wind speed: {:.1} km/h", report.current.wind_speed));
                });
            }
        });
    }
}