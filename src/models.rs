use serde_derive::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Location {
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Clone, Debug)]
pub struct CurrentWeather {
    pub temperature: f64,
    pub humidity: f64,
    pub wind_speed: f64,
    pub weather_code: i32,
}

#[derive(Clone, Debug)]
pub struct DailyForecast {
    pub date: String,
    pub temp_max: f64,
    pub temp_min: f64,
    pub weather_code: i32,
}

#[derive(Clone, Debug)]
pub struct AirQuality {
    pub european_aqi: i32,
    pub pm2_5: f64,
    pub pm10: f64,
}

#[derive(Clone, Debug)]
pub struct WeatherReport {
    pub location: Location,
    pub current: CurrentWeather,
    pub daily: Vec<DailyForecast>,
    pub air_quality: AirQuality,
}