pub mod client;
pub mod parser;

use anyhow::Result;

use crate::models::{Location, WeatherReport};

pub fn search_locations(city: &str) -> Result<Vec<Location>> {
    let geo_json = client::get_geocoding(city)?;
    parser::parse_locations(&geo_json)
}

pub fn fetch_weather_for_location(location: Location) -> Result<WeatherReport> {
    let forecast_json = client::get_forecast(location.latitude, location.longitude)?;
    let (current, daily) = parser::parse_forecast(&forecast_json)?;

    let aq_json = client::get_air_quality(location.latitude, location.longitude)?;
    let air_quality = parser::parse_air_quality(&aq_json)?;

    Ok(WeatherReport {
        location,
        current,
        daily,
        air_quality,
    })
}