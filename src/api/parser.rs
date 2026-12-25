use anyhow::{bail, Result};
use serde_derive::Deserialize;

use crate::models::{AirQuality, CurrentWeather, DailyForecast, Location};

#[derive(Deserialize)]
struct GeocodingResponse {
    results: Option<Vec<GeocodingItem>>,
}

#[derive(Deserialize)]
struct GeocodingItem {
    name: String,
    latitude: f64,
    longitude: f64,
    country: Option<String>,
    admin1: Option<String>,
    admin2: Option<String>,
}

#[derive(Deserialize)]
struct ForecastResponse {
    current: CurrentSection,
    daily: DailySection,
}

#[derive(Deserialize)]
struct CurrentSection {
    temperature_2m: f64,
    relative_humidity_2m: f64,
    wind_speed_10m: f64,
    weather_code: i32,
}

#[derive(Deserialize)]
struct DailySection {
    time: Vec<String>,
    temperature_2m_max: Vec<f64>,
    temperature_2m_min: Vec<f64>,
    weather_code: Vec<i32>,
}

#[derive(Deserialize)]
struct AirQualityResponse {
    current: AirQualitySection,
}

#[derive(Deserialize)]
struct AirQualitySection {
    european_aqi: Option<i32>,
    pm2_5: Option<f64>,
    pm10: Option<f64>,
}

pub fn parse_locations(json_text: &str) -> Result<Vec<Location>> {
    let parsed: GeocodingResponse = serde_json::from_str(json_text)?;

    let Some(results) = parsed.results else {
        bail!("Location not found!");
    };

    let mut locations = Vec::new();
    for item in results {
        let mut parts = vec![item.name];
        if let Some(admin2) = item.admin2 {
            parts.push(admin2);
        }
        if let Some(admin1) = item.admin1 {
            parts.push(admin1);
        }
        if let Some(country) = item.country {
            parts.push(country);
        }

        locations.push(Location {
            name: parts.join(", "),
            latitude: item.latitude,
            longitude: item.longitude,
        });
    }

    if locations.is_empty() {
        bail!("Location not found!");
    }

    Ok(locations)
}

pub fn parse_forecast(json_text: &str) -> Result<(CurrentWeather, Vec<DailyForecast>)> {
    let parsed: ForecastResponse = serde_json::from_str(json_text)?;

    let current = CurrentWeather {
        temperature: parsed.current.temperature_2m,
        humidity: parsed.current.relative_humidity_2m,
        wind_speed: parsed.current.wind_speed_10m,
        weather_code: parsed.current.weather_code,
    };

    let mut daily_list = Vec::new();
    for i in 0..parsed.daily.time.len() {
        if let (Some(date), Some(&temp_max), Some(&temp_min), Some(&weather_code)) = (
            parsed.daily.time.get(i),
            parsed.daily.temperature_2m_max.get(i),
            parsed.daily.temperature_2m_min.get(i),
            parsed.daily.weather_code.get(i),
        ) {
            daily_list.push(DailyForecast {
                date: date.clone(),
                temp_max,
                temp_min,
                weather_code,
            });
        }
    }

    if daily_list.is_empty() {
        bail!("There is not enough data for the 7-day forecast.");
    }

    Ok((current, daily_list))
}

pub fn parse_air_quality(json_text: &str) -> Result<AirQuality> {
    let parsed: AirQualityResponse = serde_json::from_str(json_text)?;

    Ok(AirQuality {
        european_aqi: parsed.current.european_aqi.unwrap_or(0),
        pm2_5: parsed.current.pm2_5.unwrap_or(0.0),
        pm10: parsed.current.pm10.unwrap_or(0.0),
    })
}