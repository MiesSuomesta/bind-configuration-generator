
use anyhow::Result;
use bind_generator::config::{Config, Device};
use bind_generator::bindgen::generate_bind_forward;
use bind_generator::bindgen::generate_bind_reverse;
use bind_generator::config_parser;
use std::fs;

fn main() -> Result<()> {
    let cfg = config_parser::load_config("config.toml")?;

    println!("Domain  : {}", cfg.zone.domain);
    println!("TTL     : {}", cfg.zone.ttl);
    println!("Subnet  : {}", cfg.network.subnet);
    println!("Gateway : {}", cfg.network.gateway);
    println!();

    for dev in &cfg.device {
        println!("Device: {}", dev.name);
        println!("  IP   : {}", dev.ip);
        println!("  MAC  : {}", dev.mac.as_deref().unwrap_or("-"));
        println!("  Desc : {}", dev.description.as_deref().unwrap_or("-"));
        println!("  Aliases: {:?}", dev.aliases);
        println!();
    }

    let zone = generate_bind_forward(&cfg);

    fs::write(
        format!("db.{}.forward", cfg.zone.domain),
        zone
    )?;

    println!("Generated db.{}.forward", cfg.zone.domain);

    let revzone = generate_bind_forward(&cfg);

    fs::write(
        format!("db.{}.reverse", cfg.zone.domain),
        revzone
    )?;

    println!("Generated db.{}.reverse", cfg.zone.domain);

    Ok(())
}
