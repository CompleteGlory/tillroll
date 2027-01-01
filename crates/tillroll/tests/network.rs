#![cfg(feature = "network")]
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::{Duration, Instant};
use tillroll::network::{send, NetworkError};

fn printer() -> (TcpListener, u16) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    (l, port)
}

#[test]
fn the_job_arrives_once_and_unchanged() {
    let (l, port) = printer();
    let job: Vec<u8> = (0..300_000u32).map(|i| i as u8).collect();
    let got = thread::spawn(move || {
        let mut all = Vec::new();
        l.accept().unwrap().0.read_to_end(&mut all).unwrap();
        l.set_nonblocking(true).unwrap();
        thread::sleep(Duration::from_millis(500));
        (all, l.accept().is_err())
    });
    send("127.0.0.1", port, &job).unwrap();
    let (all, only_once) = got.join().unwrap();
    assert!(all == job && only_once);
}

/// A Star printer blocks on its own status when nobody reads it.
#[test]
fn a_printer_that_talks_back_still_prints() {
    let (l, port) = printer();
    let job = vec![7u8; 4_000_000];
    let size = job.len();
    let got = thread::spawn(move || {
        let (mut s, _) = l.accept().unwrap();
        let mut buffer = vec![0u8; 16 * 1024];
        let mut read = 0;
        while read < size {
            s.write_all(&[0x23; 16 * 1024]).unwrap();
            read += s.read(&mut buffer).unwrap();
        }
        read
    });
    let begun = Instant::now();
    send("127.0.0.1", port, &job).unwrap();
    assert_eq!(got.join().unwrap(), size);
    assert!(begun.elapsed() < Duration::from_secs(10));
}

/// Windows got stuck here until the printer closed the connection.
#[test]
fn a_printer_that_never_hangs_up_does_not_hold_the_app() {
    let (l, port) = printer();
    let (done, wait) = std::sync::mpsc::channel::<()>();
    let got = thread::spawn(move || {
        let (mut s, _) = l.accept().unwrap();
        let mut all = Vec::new();
        s.read_to_end(&mut all).unwrap();
        // Keep the connection open until the sender is done.
        wait.recv_timeout(Duration::from_secs(5))
            .map(|()| all)
            .expect("send waited for the printer to hang up")
    });
    send("127.0.0.1", port, b"job").unwrap();
    done.send(()).unwrap();
    assert_eq!(got.join().unwrap(), b"job");
}

#[test]
fn a_printer_that_is_off_is_unreachable() {
    let (l, port) = printer();
    drop(l);
    let e = send("127.0.0.1", port, b"x").unwrap_err();
    assert!(matches!(e, NetworkError::Unreachable(_)), "{e:?}");
    let e = send("no-such-printer.invalid", port, b"x").unwrap_err();
    assert_eq!(e.reason(), "unreachable");
}

#[test]
fn a_printer_that_comes_back_is_reached_by_a_later_try() {
    let (l, port) = printer();
    drop(l);
    let got = thread::spawn(move || {
        thread::sleep(Duration::from_millis(150));
        let l = TcpListener::bind(("127.0.0.1", port)).unwrap();
        let mut all = Vec::new();
        l.accept().unwrap().0.read_to_end(&mut all).unwrap();
        all
    });
    send("127.0.0.1", port, b"job").unwrap();
    assert_eq!(got.join().unwrap(), b"job");
}

#[test]
fn a_connection_cut_mid_job_is_a_failure() {
    let (l, port) = printer();
    thread::spawn(move || {
        let (mut s, _) = l.accept().unwrap();
        let _ = s.read(&mut [0u8; 1024]);
    });
    let e = send("127.0.0.1", port, &vec![1u8; 20_000_000]).unwrap_err();
    assert_eq!(e.reason(), "io");
}
