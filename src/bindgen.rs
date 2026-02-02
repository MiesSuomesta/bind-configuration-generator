use crate::config::{Config, Device};
use crate::comment::device_comment;

fn reverse_ptr(dev: &Device, domain: &str) -> Option<String> {
    let parts: Vec<&str> = dev.ip.split('.').collect();
    if parts.len() != 4 {
        return None;
    }

    let octet3 = parts[2];
    let octet4 = parts[3];

    Some(format!("{}.{}", octet4, octet3))
}

pub fn generate_bind_reverse(cfg: &Config) -> String {
    let mut out = String::new();

    // Reverse zone name for /16
    let zone_name = "168.192.in-addr.arpa";

    // Header
    out.push_str(&format!(
        "$TTL {}\n@ IN SOA ns1.{}. hostmaster.{}. (\n",
        cfg.zone.ttl,
        cfg.zone.domain,
        cfg.zone.domain
    ));

    out.push_str(&format!(
    "@   IN NS ns1.{}.\n\n",
        cfg.zone.domain
    ));

    out.push_str("    2026020201 ; serial\n");
    out.push_str("    3600       ; refresh\n");
    out.push_str("    1800       ; retry\n");
    out.push_str("    604800     ; expire\n");
    out.push_str("    300        ; minimum\n");
    out.push_str(")\n\n");

    // NS
    out.push_str(&format!(
        "@   IN NS ns1.{}.\n\n",
        cfg.zone.domain
    ));

    // Devices
    for dev in &cfg.device {
        if let Some(ptr) = reverse_ptr(dev, &cfg.zone.domain) {
            out.push_str(&device_comment(dev, &cfg.zone));
            out.push('\n');

            out.push_str(&format!(
                "{:<8} IN PTR {}.\n\n",
                ptr,
                format!("{}.{}", dev.name, cfg.zone.domain)
            ));
        }
    }

    out
}

pub fn generate_bind_forward(cfg: &Config) -> String {
    let mut out = String::new();

    // Header
    out.push_str(&format!(
        "$TTL {}\n@ IN SOA ns1.{}. hostmaster.{}. (\n",
        cfg.zone.ttl,
        cfg.zone.domain,
        cfg.zone.domain
    ));

    out.push_str("    2026020201 ; serial\n");
    out.push_str("    3600       ; refresh\n");
    out.push_str("    1800       ; retry\n");
    out.push_str("    604800     ; expire\n");
    out.push_str("    300        ; minimum\n");
    out.push_str(")\n\n");

    // NS
    out.push_str(&format!(
        "@   IN NS ns1.{}.\n\n",
        cfg.zone.domain
    ));

    // ns1:lle IP
    out.push_str(&format!(
        "ns1 IN A {}\n\n",
        cfg.zone.ip
    ));

    // Devices
    for dev in &cfg.device {
        out.push_str(&device_comment(dev, &cfg.zone));
        out.push('\n');

        // primary A record
        out.push_str(&format!(
            "{:<20} IN A {}\n",
            dev.name,
            dev.ip
        ));

        // aliases
        for alias in &dev.aliases {
            out.push_str(&format!(
                "{:<20} IN A {}\n",
                alias,
                dev.ip
            ));
        }

        out.push('\n');
    }

    out
}
