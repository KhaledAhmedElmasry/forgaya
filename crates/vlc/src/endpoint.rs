use std::io;
use std::net::{Ipv4Addr, TcpListener};

/// Where one VLC window listens, and the password it asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Endpoint {
    pub(crate) port: u16,
    pub(crate) password: String,
}

impl Endpoint {
    /// A free port on this computer and a new random password.
    pub(crate) fn create() -> io::Result<Self> {
        Ok(Self {
            port: free_port()?,
            password: random_password()?,
        })
    }
}

fn free_port() -> io::Result<u16> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;

    Ok(listener.local_addr()?.port())
}

fn random_password() -> io::Result<String> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes)?;

    Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_window_gets_its_own_long_password() {
        let first = Endpoint::create().unwrap();
        let second = Endpoint::create().unwrap();

        assert_ne!(first.password, second.password);
        assert_eq!(first.password.len(), 32);
        assert!(first.password.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn the_port_is_free_to_listen_on() {
        let endpoint = Endpoint::create().unwrap();

        assert_ne!(endpoint.port, 0);
        TcpListener::bind((Ipv4Addr::LOCALHOST, endpoint.port)).unwrap();
    }
}
