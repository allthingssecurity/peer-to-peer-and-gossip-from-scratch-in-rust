//! A pretend post office with its own clock, in thousandths of a second.
use crate::dice::Dice;
use std::collections::BTreeMap;
use std::net::SocketAddr;

pub type Addr = SocketAddr;

/// The address of member number `n`.
pub fn house(n: usize) -> Addr {
    Addr::from(([10, 0, (n / 256) as u8, (n % 256) as u8], 7000))
}

/// The number of the member who lives at this address.
pub fn number(addr: Addr) -> usize {
    match addr.ip() {
        std::net::IpAddr::V4(ip) => {
            ip.octets()[2] as usize * 256 + ip.octets()[3] as usize
        }
        _ => 0,
    }
}

pub struct Post<L> {
    pub now: u64,
    pub lose: usize,
    pub sent: usize,
    pub dice: Dice,
    /// Sorted by the time at which each letter arrives.
    bags: BTreeMap<(u64, usize), (Addr, Addr, L)>,
}

impl<L> Post<L> {
    pub fn new(lose: usize, seed: u64) -> Self {
        Post {
            now: 0,
            lose,
            sent: 0,
            dice: Dice(seed),
            bags: BTreeMap::new(),
        }
    }

    /// Takes a letter. It needs 10 to 60 thousandths of a second.
    pub fn send(&mut self, from: Addr, to: Addr, letter: L) {
        self.sent += 1;
        let arrives = self.now + 10 + self.dice.below(51) as u64;
        if !self.dice.percent(self.lose) {
            self.bags.insert((arrives, self.sent), (from, to, letter));
        }
    }

    /// The next letter that arrives before `until`, and turns the clock.
    pub fn next(&mut self, until: u64) -> Option<(Addr, Addr, L)> {
        match self.bags.first_key_value() {
            Some(((arrives, _), _)) if *arrives < until => {
                self.now = *arrives;
                self.bags.pop_first().map(|(_, bag)| bag)
            }
            _ => {
                self.now = until;
                None
            }
        }
    }
}
