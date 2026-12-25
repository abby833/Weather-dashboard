use std::fmt::Write;
use anyhow::{anyhow, Result};

fn encode_query(input: &str) -> Result<String> {
    let mut encoded = String::new();
    for byte in input.trim().bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char);
            }
            _ => {
                write!(&mut encoded, "%{byte:02X}")?;
            }
        }
    }
    Ok(encoded)
}

fn http_get(url: &str) -> Result<String> {
    let mut response = match ureq::get(url).call() {
        Ok(resp) => resp,
        Err(err) => return Err(anyhow!("HTTP request failed: {err}")),
    };

    match response.body_mut().read_to_string() {
        Ok(body) => Ok(body),
        Err(err) => Err(anyhow!("Failed to read HTTP body: {err}")),
    }
}

pub fn get_geocoding(city: &str) -> Result<String> {
    let trimmed = city.trim();
    if trimmed.is_empty() {
        return Err(anyhow!("City name cannot be empty"));
    }

    let encoded = encode_query(trimmed)?;
    let url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={encoded}&count=10&language=en&format=json"
    );
    http_get(&url)
}

pub fn get_forecast(latitude: f64, longitude: f64) -> Result<String> {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={latitude}&longitude={longitude}&current=temperature_2m,relative_humidity_2m,wind_speed_10m,weather_code&daily=temperature_2m_max,temperature_2m_min,weather_code&forecast_days=7&timezone=auto"
    );
    http_get(&url)
}

pub fn get_air_quality(latitude: f64, longitude: f64) -> Result<String> {
    let url = format!(
        "https://air-quality-api.open-meteo.com/v1/air-quality?latitude={latitude}&longitude={longitude}&current=european_aqi,pm2_5,pm10"
    );
    http_get(&url)
}