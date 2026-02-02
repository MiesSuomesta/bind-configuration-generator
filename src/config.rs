
use serde::Deserialize;

fn empty_string_as_none<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let opt = Option::<String>::deserialize(deserializer)?;
    Ok(opt.filter(|s| !s.trim().is_empty()))
}

#[derive(Debug, Deserialize)]
pub struct Config {
    pub zone: Zone,
    pub network: Network,
    pub device: Vec<Device>,
}

#[derive(Debug, Deserialize)]
pub struct Zone {
    pub domain: String,
    pub ttl: u32,
    pub ip: String,
}

#[derive(Debug, Deserialize)]
pub struct Network {
    pub subnet: String,
    pub gateway: String,
}

#[derive(Debug, Deserialize)]
pub struct Device {
    pub name: String,
    pub ip: String,
    
    #[serde(deserialize_with = "empty_string_as_none")]
    pub mac: Option<String>,

    pub description: Option<String>,
    pub aliases: Vec<String>,
}

