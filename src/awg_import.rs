use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE},
    Engine,
};
use flate2::bufread::ZlibDecoder;
use serde_json::Value;
use std::io::Read;

const INVALID: &str = "AWG: некорректная ссылка vpn://.";
const UNSUPPORTED: &str = "AWG: нужна ссылка с одной готовой конфигурацией AmneziaWG.";
const MAX_JSON: usize = 1024 * 1024;

fn unpack(bytes: &[u8]) -> Result<Value, &'static str> {
    if let Ok(value) = serde_json::from_slice(bytes) {
        return Ok(value);
    }
    // Qt qCompress prepends the original size in network byte order.
    let size = u32::from_be_bytes(bytes.get(..4).ok_or(INVALID)?.try_into().unwrap()) as usize;
    let (stream, expected) = if size <= MAX_JSON {
        (&bytes[4..], Some(size))
    } else {
        (bytes, None)
    };
    let mut decoder = ZlibDecoder::new(stream);
    let mut plain = Vec::new();
    decoder
        .by_ref()
        .take(MAX_JSON as u64 + 1)
        .read_to_end(&mut plain)
        .map_err(|_| INVALID)?;
    if plain.len() > MAX_JSON
        || expected.is_some_and(|n| n != plain.len())
        || !decoder.get_ref().is_empty()
    {
        return Err(INVALID);
    }
    serde_json::from_slice(&plain).map_err(|_| INVALID)
}

pub fn decode(input: &str) -> Result<String, &'static str> {
    let Some(link) = input.strip_prefix("vpn://") else {
        return Ok(input.to_owned());
    };
    if link.len() > 65536 {
        return Err(INVALID);
    }
    let mut data: String = link.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    while !data.len().is_multiple_of(4) {
        data.push('=');
    }
    let bytes = URL_SAFE
        .decode(&data)
        .or_else(|_| STANDARD.decode(&data))
        .map_err(|_| INVALID)?;
    let root = unpack(&bytes)?;
    let mut configs = root["containers"]
        .as_array()
        .ok_or(UNSUPPORTED)?
        .iter()
        .flat_map(|item| {
            ["awg", "awg2", "awg3"]
                .into_iter()
                .filter_map(move |key| item.get(key))
        })
        .filter_map(|obj| obj.get("last_config"));
    let raw = configs.next().ok_or(UNSUPPORTED)?;
    if configs.next().is_some() {
        return Err(UNSUPPORTED);
    }
    let parsed;
    let last = if let Some(text) = raw.as_str() {
        parsed = serde_json::from_str::<Value>(text).map_err(|_| INVALID)?;
        &parsed
    } else {
        raw
    };
    let mut config = last["config"]
        .as_str()
        .ok_or(UNSUPPORTED)?
        .trim()
        .to_owned();
    for (marker, key) in [("$PRIMARY_DNS", "dns1"), ("$SECONDARY_DNS", "dns2")] {
        if config.contains(marker) {
            let address = root[key].as_str().ok_or(UNSUPPORTED)?.trim();
            address.parse::<std::net::IpAddr>().map_err(|_| INVALID)?;
            config = config.replace(marker, address);
        }
    }
    if config.is_empty() || config.len() > 65536 {
        return Err(INVALID);
    }
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{write::ZlibEncoder, Compression};
    use serde_json::json;
    use std::io::Write;

    fn link(value: Value) -> String {
        let json = value.to_string();
        let mut writer = ZlibEncoder::new(
            (json.len() as u32).to_be_bytes().to_vec(),
            Compression::default(),
        );
        writer.write_all(json.as_bytes()).unwrap();
        format!(
            "vpn://{}",
            URL_SAFE
                .encode(writer.finish().unwrap())
                .trim_end_matches('=')
        )
    }

    #[test]
    fn imports_amnezia_and_preserves_endpoint() {
        let conf = "[Interface]\nDNS = $PRIMARY_DNS, $SECONDARY_DNS\nS4 = 12\n[Peer]\nEndpoint = relay.example.org:51234";
        let last = json!({"config":conf});
        for value in [last.clone(), Value::String(last.to_string())] {
            let url = link(
                json!({"dns1":"1.1.1.1","dns2":"::1","hostName":"another.example.org",
                "containers":[{"awg":{"last_config":value}}]}),
            );
            assert_eq!(
                decode(&url).unwrap(),
                conf.replace("$PRIMARY_DNS, $SECONDARY_DNS", "1.1.1.1, ::1")
            );
        }
        assert_eq!(decode(conf).unwrap(), conf);
    }

    #[test]
    fn rejects_bad_links_and_ambiguous_profiles() {
        assert!(decode("vpn://!").is_err());
        assert!(decode(&link(json!({"containers":[{"xray":{}}]}))).is_err());
        let item = json!({"awg":{"last_config":{"config":"[Interface]"}}});
        assert!(decode(&link(json!({"containers":[item,item]}))).is_err());
        assert!(decode(&link(json!({"padding":"x".repeat(MAX_JSON+1)}))).is_err());
    }
}
