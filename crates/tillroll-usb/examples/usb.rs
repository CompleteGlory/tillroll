//! `cargo run --example usb` lists the printers.
//! `cargo run --example usb -- "<id>" [baud]` prints a short test on one.
use tillroll_usb::{list, send, SendOptions};

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(id) = args.next() else {
        let printers = list();
        if printers.is_empty() {
            println!("No USB printer found.");
        }
        for p in printers {
            let note = if p.needs_permission {
                "  (needs permission)"
            } else {
                ""
            };
            println!("{}{note}\n    {}", p.name, p.id.encode());
        }
        return;
    };
    let options = SendOptions {
        baud: args.next().and_then(|b| b.parse().ok()),
        strict: true,
    };
    // ESC @, a line of text, five blank lines.
    match send(&id, b"\x1b@tillroll USB test\n\x1bd\x05", options) {
        Ok(()) => println!("Sent."),
        Err(e) => {
            eprintln!("{} ({e})", e.reason());
            std::process::exit(1);
        }
    }
}
