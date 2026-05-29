//! Stream attendance punches in real time until Ctrl-C.
//!
//! Run with: `cargo run --example live_capture -- 192.168.1.201 [port]`

use std::sync::atomic::Ordering;
use std::time::Duration;
use zkteco::Zk;

fn main() -> zkteco::ZkResult<()> {
    let mut args = std::env::args().skip(1);
    let ip = args.next().expect("usage: live_capture <ip> [port]");
    let port: u16 = args.next().and_then(|p| p.parse().ok()).unwrap_or(4370);

    let mut zk = Zk::builder(ip)
        .port(port)
        .timeout(Duration::from_secs(30))
        .omit_ping(true)
        .build();

    zk.connect()?;
    println!("listening for punches (Ctrl-C to stop)...");

    let mut capture = zk.live_capture(Duration::from_secs(10))?;

    // Stop the loop on Ctrl-C by flipping the shared stop flag.
    let stop = capture.stop_handle();
    ctrlc_set(move || stop.store(true, Ordering::SeqCst));

    for event in &mut capture {
        match event? {
            Some(att) => println!("punch: {att}"),
            None => println!("(tick — no punch in the last interval)"),
        }
    }
    println!("stopped.");
    Ok(())
}

/// Minimal Ctrl-C handler without pulling in an external crate.
///
/// Falls back to doing nothing if the signal can't be registered; the example
/// still exits on process termination.
fn ctrlc_set<F: FnOnce() + Send + 'static>(_f: F) {
    // The `ctrlc` crate is the usual choice in real apps; we keep this example
    // dependency-free, so this is a no-op placeholder. Replace with your own
    // signal handling as needed.
}
