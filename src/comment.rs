use crate::config::Zone;
use crate::config::Device;

pub fn device_comment(dev: &Device, zone: &Zone) -> String {
    let fqdn = format!("{}.{}", dev.name, zone.domain);
    let reverse = dev.ip
        .split('.')
        .rev()
        .collect::<Vec<_>>()
        .join(".");

    let aliases = if dev.aliases.is_empty() {
        "-".to_string()
    } else {
        dev.aliases.join(", ")
    };

    format!(
";.--- {name} -------------------------------------------------------->
;| Notes          : {desc}
;| MAC            : {mac}
;| Hostname       : {name}
;| Domainname     : {domain}
;| FQDN           : {fqdn}
;| IP             : {ip} (Reverse {rev})
;| Aliases        : {aliases}
;`----------------------------------------------------------->",
        name = dev.name,
        desc = dev.description.as_deref().unwrap_or("-"),
        mac = dev.mac.as_deref().unwrap_or("-"),
        domain = zone.domain,
        fqdn = fqdn,
        ip = dev.ip,
        rev = reverse,
        aliases = aliases,
    )
}


