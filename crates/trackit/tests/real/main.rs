//! The same stories with the real code of TrackIt, running on this computer.
//! `docs/development.md` says how to start it. They run when `FORGAYA_REAL_TRACKIT` is
//! its address, and never ask anything but this computer.

#[path = "../agreed/mod.rs"]
mod agreed;

const PASSWORD: &str = "made-up-password1";

/// It is `None` when nobody started a TrackIt for these tests.
fn address() -> Option<String> {
    let address = std::env::var("FORGAYA_REAL_TRACKIT").ok()?;
    let port = address.strip_prefix("http://127.0.0.1:");
    assert!(
        port.is_some_and(|port| port.parse::<u16>().is_ok()),
        "FORGAYA_REAL_TRACKIT has to be on this computer, such as http://127.0.0.1:3000"
    );
    Some(address)
}

#[test]
fn it_answers_as_agreed() {
    let Some(address) = address() else { return };

    agreed::answers_as_agreed(&address, PASSWORD);
}
