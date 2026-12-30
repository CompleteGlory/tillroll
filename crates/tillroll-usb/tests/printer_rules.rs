//! `testdata/printer_rules.txt`, the cases the Android plugin is checked with too.
use tillroll_usb::model::{classify, refind, refind_strict, EndpointInfo, InterfaceInfo};
use tillroll_usb::{PrinterId, UsbPrinter};

fn hex(s: &str) -> u16 {
    u16::from_str_radix(s, 16).unwrap()
}

fn connected(list: &str) -> Vec<UsbPrinter> {
    list.split_whitespace()
        .map(|id| UsbPrinter {
            id: PrinterId::decode(id).unwrap(),
            name: String::new(),
            needs_permission: false,
        })
        .collect()
}

fn interfaces(list: &str) -> Vec<InterfaceInfo> {
    list.split_whitespace()
        .map(|one| {
            let f: Vec<&str> = one.split(':').collect();
            InterfaceInfo {
                number: f[0].parse().unwrap(),
                alt: f[1].parse().unwrap(),
                class: hex(f[2]) as u8,
                subclass: hex(f[3]) as u8,
                protocol: 0,
                endpoints: f[4]
                    .split(',')
                    .map(|e| EndpointInfo {
                        address: hex(&e[..2]) as u8,
                        bulk: e.ends_with('b'),
                    })
                    .collect(),
            }
        })
        .collect()
}

#[test]
fn the_shared_cases_hold() {
    let mut run = 0;
    for line in include_str!("../testdata/printer_rules.txt").lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split('|').collect();
        match f[0] {
            "id" => {
                let id = PrinterId::decode(f[1]);
                assert_eq!(id.is_some(), f[2] == "ok", "{line}");
                if let Some(id) = id {
                    assert_eq!(id.encode(), f[1], "{line}");
                }
            }
            "find" => {
                let saved = PrinterId::decode(f[1]).unwrap();
                let now = connected(f[2]);
                let at = |p: &UsbPrinter| {
                    now.iter()
                        .position(|q| std::ptr::eq(p, q))
                        .unwrap()
                        .to_string()
                };
                let found = refind(&saved, &now).map(&at).unwrap_or_else(|| "-".into());
                assert_eq!(found, f[3], "{line}");
                let strict = match refind_strict(&saved, &now) {
                    Ok(p) => at(p),
                    Err(e) => e.reason().to_string(),
                };
                assert_eq!(strict, f[4], "strict: {line}");
            }
            "kind" => {
                let route = classify(hex(f[1]), &interfaces(f[2]))
                    .map(|r| {
                        format!(
                            "{} {} {} {:02x}",
                            r.kind.as_str(),
                            r.interface,
                            r.alt,
                            r.endpoint
                        )
                    })
                    .unwrap_or_else(|| "-".into());
                assert_eq!(route, f[3], "{line}");
            }
            other => panic!("unknown case {other}"),
        }
        run += 1;
    }
    assert!(run > 25, "only {run} cases read");
}
