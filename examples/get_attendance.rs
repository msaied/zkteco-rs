//! Download all attendance records from the device.
//!
//! Run with: `cargo run --example get_attendance -- 192.168.1.201 [port]`

use std::time::Duration;
use zkteco::Zk;

fn main() -> zkteco::ZkResult<()> {
    let mut args = std::env::args().skip(1);
    let ip = args.next().expect("usage: get_attendance <ip> [port]");
    let port: u16 = args.next().and_then(|p| p.parse().ok()).unwrap_or(4370);

    let mut zk = Zk::builder(ip)
        .port(port)
        .timeout(Duration::from_secs(15))
        .omit_ping(true)
        .build();

    zk.connect()?;
    zk.disable_device()?;
    let logs = zk.get_attendance()?;
    zk.enable_device()?;
    zk.disconnect()?;

    println!("{} records", logs.len());
    for a in logs {
        println!(
            "  {} user={} status={} {}",
            a.timestamp,
            a.user_id,
            a.status,
            a.punch_label()
        );
    }
    Ok(())
}
