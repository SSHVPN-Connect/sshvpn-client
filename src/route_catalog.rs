//! Resolve named routing entries and validate changes before committing them.
use crate::profiles::{Ipv4Prefix, Ipv4Routing, RouteSite, MAX_ROUTES};
use std::collections::BTreeSet;

pub(crate) const IPLIST: &str = "https://iplist.opencck.org/?format=json&data=cidr4";
pub(crate) type Catalog = std::collections::BTreeMap<String, Vec<String>>;

pub(crate) fn fetch(url: &str) -> Result<Vec<u8>, ()> {
    crate::http::get(url, "SSH-Tunnel").map_err(|_| ())
}

pub(crate) fn catalog(bytes: &[u8]) -> Result<Catalog, ()> {
    let mut items: Catalog = serde_json::from_slice(bytes).map_err(|_| ())?;
    items.retain(|name, v| {
        !name.is_empty()
            && name.len() <= 253
            && !name.chars().any(char::is_control)
            && !v.is_empty()
    });
    if items.is_empty() {
        return Err(());
    }
    Ok(items)
}

pub(crate) fn from_iplist(name: &str, values: &[String]) -> Result<RouteSite, ()> {
    let mut result = BTreeSet::new();
    for value in values {
        let (ip, len) = Ipv4Prefix::parse(value).ok_or(())?.parts();
        if len < 7 {
            return Err(());
        }
        // IPList sometimes joins two /8s into a /7 including loopback.
        for n in 0..if len == 7 { 2 } else { 1 } {
            let addr = std::net::Ipv4Addr::from(u32::from(ip) + (n << 24));
            if addr.is_private()
                || addr.is_loopback()
                || addr.is_link_local()
                || addr.is_documentation()
                || matches!(
                    addr.octets(),
                    [0, ..] | [100, 64..=127, ..] | [198, 18..=19, ..] | [224..=255, ..]
                )
            {
                continue;
            }
            result.insert((addr, len.max(8)));
        }
    }
    if result.is_empty() {
        return Err(());
    }
    Ok(RouteSite {
        name: name.into(),
        iplist: true,
        networks: result
            .into_iter()
            .map(|(ip, len)| format!("{ip}/{len}"))
            .collect(),
    })
}

pub(crate) fn domain(input: &str) -> Option<String> {
    let s = input.trim();
    if s.len() > 2048 || s.chars().any(char::is_whitespace) {
        return None;
    }
    let url = url::Url::parse(&if s.contains("://") {
        s.into()
    } else {
        format!("https://{s}")
    })
    .ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    let name = url.domain()?.trim_end_matches('.');
    if name.len() > 253
        || !name.contains('.')
        || name.split('.').any(|s| {
            s.is_empty()
                || s.len() > 63
                || s.starts_with('-')
                || s.ends_with('-')
                || !s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        })
    {
        return None;
    }
    Some(name.to_string())
}

pub(crate) fn resolve(
    name: &str,
    iplist: bool,
    get: impl Fn(&str) -> Result<Vec<u8>, ()>,
) -> Result<RouteSite, ()> {
    if iplist {
        let mut url = url::Url::parse(IPLIST).map_err(|_| ())?;
        url.query_pairs_mut().append_pair("site", name);
        let items = catalog(&get(url.as_str())?)?;
        return from_iplist(name, items.get(name).ok_or(())?);
    }
    if domain(name).is_none() {
        // Legacy labels have no portal ID. Never guess between multiple matches.
        let items = catalog(&get(IPLIST)?)?;
        return legacy_site(name, &items);
    }
    let host = domain(name).ok_or(())?;
    let data: serde_json::Value = serde_json::from_slice(&get(&format!(
        "https://dns.google/resolve?name={host}&type=A"
    ))?)
    .map_err(|_| ())?;
    dns_site(host, data)
}

fn legacy_site(name: &str, items: &Catalog) -> Result<RouteSite, ()> {
    let old = name.split_whitespace().next().ok_or(())?;
    let mut matches = items.iter().filter(|(k, _)| {
        k.split('.')
            .next()
            .is_some_and(|s| s.eq_ignore_ascii_case(old))
    });
    let (_, values) = matches.next().ok_or(())?;
    if matches.next().is_some() {
        return Err(());
    }
    let mut site = from_iplist(name, values)?;
    site.iplist = false;
    Ok(site)
}

fn dns_site(host: String, data: serde_json::Value) -> Result<RouteSite, ()> {
    if data["Status"] != 0 {
        return Err(());
    }
    let mut networks = BTreeSet::new();
    for entry in data["Answer"].as_array().ok_or(())? {
        if entry["type"] != 1 {
            continue;
        }
        let ip = entry["data"]
            .as_str()
            .ok_or(())?
            .parse::<std::net::Ipv4Addr>()
            .map_err(|_| ())?;
        if ip.is_private()
            || ip.is_loopback()
            || ip.is_link_local()
            || matches!(
                ip.octets(),
                [0, ..] | [100, 64..=127, ..] | [198, 18..=19, ..] | [224..=255, ..]
            )
        {
            return Err(());
        }
        networks.insert(format!("{ip}/32"));
    }
    if networks.is_empty() || networks.len() > MAX_ROUTES {
        return Err(());
    }
    Ok(RouteSite {
        name: host,
        networks: networks.into_iter().collect(),
        iplist: false,
    })
}

pub(crate) struct Batch {
    pub(crate) sites: Vec<RouteSite>,
    pub(crate) failed: Vec<String>,
}

pub(crate) fn refresh_all(
    mut sites: Vec<RouteSite>,
    get: impl Fn(&str) -> Result<Vec<u8>, ()>,
) -> Batch {
    let mut failed = Vec::new();
    let catalog = std::cell::LazyCell::new(|| get(IPLIST).and_then(|bytes| catalog(&bytes)));
    for site in &mut sites {
        let result = if site.iplist {
            catalog
                .as_ref()
                .map_err(|_| ())
                .and_then(|items| from_iplist(&site.name, items.get(&site.name).ok_or(())?))
        } else if domain(&site.name).is_none() {
            catalog
                .as_ref()
                .map_err(|_| ())
                .and_then(|items| legacy_site(&site.name, items))
        } else {
            resolve(&site.name, false, &get)
        };
        match result {
            Ok(new) => *site = new,
            Err(()) => failed.push(site.name.clone()),
        }
    }
    Batch { sites, failed }
}

pub(crate) fn apply(routing: &mut Ipv4Routing, site: RouteSite) -> Result<bool, String> {
    let mut next = routing.clone();
    let previous = next.sites.iter_mut().find(|s| s.name == site.name);
    let updated = previous.is_some();
    if let Some(old) = previous {
        *old = site
    } else {
        next.sites.push(site)
    }
    next.routes()?;
    routing.sites = next.sites;
    Ok(updated)
}
