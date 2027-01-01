//! USB printers on macOS: nusb (IOKit) for printer-class and vendor-class
//! heads, plus the `/dev/cu.*` ports of USB serial adapters. No permission prompt is needed
//! to list or write on a desktop app, so `needs_permission` is always false.

use std::collections::HashSet;
use std::ffi::CStr;
use std::fs;

use core_foundation::base::{CFType, TCFType};
use core_foundation::string::CFString;
use io_kit_sys::keys::kIOServicePlane;
use io_kit_sys::types::{io_object_t, IOOptionBits};
use io_kit_sys::{
    kIOMasterPortDefault, kIORegistryIterateParents, kIORegistryIterateRecursively, IOIteratorNext,
    IOObjectRelease, IORegistryEntrySearchCFProperty, IOServiceGetMatchingServices,
    IOServiceMatching,
};
use nusb::MaybeFuture;

use crate::model::{self, Kind, PrinterId, UsbPrinter};
use crate::{serial_unix, usbdev, PrintError};

/// Every USB printer on this machine now (any order; lib.rs sorts and dedups).
pub(crate) fn list() -> Vec<UsbPrinter> {
    let mut out = list_usb();
    out.extend(list_serial());
    out
}

/// Write `bytes` to `printer` (already re-found), in chunks with a timeout.
/// `baud` is for a serial printer.
pub(crate) fn write(printer: &UsbPrinter, bytes: &[u8], baud: u32) -> Result<(), PrintError> {
    match printer.id.kind {
        Kind::Serial => serial_unix::write(&printer.id.hint, bytes, baud),
        Kind::Printer | Kind::Vendor => usbdev::write(printer, bytes, false),
        Kind::Queue => Err(PrintError::Unsupported),
    }
}

fn list_usb() -> Vec<UsbPrinter> {
    let Ok(devices) = nusb::list_devices().wait() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for info in devices {
        let vid = info.vendor_id();
        if model::is_serial_bridge(vid) {
            continue;
        }
        if !info
            .interfaces()
            .any(|i| i.class() == 7 || i.class() == 0xFF)
        {
            continue;
        }
        let Ok(device) = info.open().wait() else {
            continue;
        };
        let Ok(cfg) = device.active_configuration() else {
            continue;
        };
        let Some(route) = model::classify(vid, &usbdev::interfaces_of(&cfg)) else {
            continue;
        };
        out.push(UsbPrinter {
            id: PrinterId {
                platform: model::PLATFORM.to_string(),
                kind: route.kind,
                vid: Some(vid),
                pid: Some(info.product_id()),
                serial: info.serial_number().map(str::to_string),
                hint: format!("usb:{:x}", info.location_id()),
            },
            name: model::display_name(
                info.manufacturer_string(),
                info.product_string(),
                Some(vid),
                Some(info.product_id()),
            ),
            needs_permission: false,
        });
    }
    out
}

/// A device found in the system's device tree, released when dropped.
struct Service(io_object_t);

impl Drop for Service {
    fn drop(&mut self) {
        // SAFETY: this owns the one reference the iterator handed over.
        unsafe { IOObjectRelease(self.0) };
    }
}

impl Service {
    /// The value of `key` on this device or, with `parents`, on the nearest
    /// device it is attached to.
    fn property(&self, key: &'static str, parents: bool) -> Option<CFType> {
        let key = CFString::from_static_string(key);
        let options: IOOptionBits = if parents {
            kIORegistryIterateRecursively | kIORegistryIterateParents
        } else {
            0
        };
        // SAFETY: the service and the key live through the call; the returned
        // value is ours to release, which `CFType` does.
        unsafe {
            let value = IORegistryEntrySearchCFProperty(
                self.0,
                kIOServicePlane,
                key.as_concrete_TypeRef(),
                std::ptr::null(),
                options,
            );
            (!value.is_null()).then(|| CFType::wrap_under_create_rule(value))
        }
    }

    /// Part of a USB device: only those carry a USB vendor id above them.
    fn is_usb(&self) -> bool {
        self.property("idVendor", true).is_some()
    }
}

/// Every device of an IOKit class; `None` when the system would not say.
fn services(class: &CStr) -> Option<Vec<Service>> {
    let mut found = 0;
    // SAFETY: `class` is a C string, `found` is writable, and the call takes
    // over the matching dictionary.
    let result = unsafe {
        let matching = IOServiceMatching(class.as_ptr());
        IOServiceGetMatchingServices(kIOMasterPortDefault, matching, &mut found)
    };
    if result != 0 {
        return None;
    }
    let found = Service(found);
    let mut out = Vec::new();
    loop {
        // SAFETY: `found` is the live iterator from the call above.
        match unsafe { IOIteratorNext(found.0) } {
            0 => return Some(out),
            next => out.push(Service(next)),
        }
    }
}

/// The `/dev/cu.*` paths that belong to a USB device. A paired Bluetooth
/// speaker gets such a port too, named like any other, so the name alone
/// cannot tell.
fn usb_serial_paths() -> Option<HashSet<String>> {
    Some(
        services(c"IOSerialBSDClient")?
            .iter()
            .filter(|port| port.is_usb())
            .filter_map(|port| port.property("IOCalloutDevice", false))
            .filter_map(|path| Some(path.downcast::<CFString>()?.to_string()))
            .collect(),
    )
}

/// Whether to offer a port. When the system did not say which ports are USB
/// (`usb` is `None`), the name decides, so a real printer is never lost.
fn offered(name: &str, usb: Option<&HashSet<String>>) -> bool {
    wanted_serial(name) && usb.is_none_or(|usb| usb.contains(&format!("/dev/{name}")))
}

/// A `/dev/cu.*` name worth offering: not the Bluetooth ports or the console.
fn wanted_serial(name: &str) -> bool {
    name.starts_with("cu.")
        && name != "cu.debug-console"
        && !name.contains("Bluetooth")
        && !name.contains("debug-console")
}

/// What Settings calls a serial port, with the chip when the name shows it.
fn serial_label(name: &str) -> String {
    let chip = if name.contains("wchusbserial") {
        "CH340"
    } else if name.contains("SLAB_USBtoUART") {
        "CP210x"
    } else if name.contains("usbserial-") || name.contains("usbmodem") {
        "USB serial"
    } else {
        return name.to_string();
    };
    if chip == "USB serial" {
        format!("USB serial ({name})")
    } else {
        format!("{chip} USB serial ({name})")
    }
}

fn list_serial() -> Vec<UsbPrinter> {
    let Ok(rd) = fs::read_dir("/dev") else {
        return Vec::new();
    };
    let usb = usb_serial_paths();
    rd.filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| offered(n, usb.as_ref()))
        .map(|n| UsbPrinter {
            id: PrinterId {
                platform: model::PLATFORM.to_string(),
                kind: Kind::Serial,
                vid: None,
                pid: None,
                serial: None,
                hint: format!("/dev/{n}"),
            },
            name: serial_label(&n),
            needs_permission: false,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bluetooth_speaker_is_not_offered() {
        let usb = HashSet::from(["/dev/cu.usbserial-110".to_string()]);
        assert!(offered("cu.usbserial-110", Some(&usb)));
        assert!(!offered("cu.Speaker", Some(&usb)));
    }

    #[test]
    fn the_name_decides_when_the_system_does_not_say() {
        assert!(offered("cu.usbserial-110", None));
        assert!(!offered("cu.Bluetooth-Incoming-Port", None));
        assert!(!offered("cu.debug-console", None));
    }

    #[test]
    fn the_system_says_which_ports_are_usb() {
        assert!(usb_serial_paths().is_some());
    }
}
