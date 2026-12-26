//! A home router: a door that opens only from the inside.
use crate::pretend::Addr;
use std::net::IpAddr;

struct Way {
    inside: Addr,
    /// The only one who may use this way. `None`: whoever we wrote to.
    only: Option<Addr>,
    outside: Addr,
    written_to: Vec<Addr>,
}

pub struct Router {
    ip: IpAddr,
    /// A strict router opens a new way for each address we write to.
    strict: bool,
    ways: Vec<Way>,
    next_port: u16,
}

impl Router {
    pub fn new(ip: [u8; 4], strict: bool) -> Self {
        Router {
            ip: ip.into(),
            strict,
            ways: vec![],
            next_port: 40001,
        }
    }

    /// A letter goes out. The world sees the address that comes back.
    pub fn out(&mut self, inside: Addr, to: Addr) -> Addr {
        let only = self.strict.then_some(to);
        let same = |way: &&mut Way| way.inside == inside && way.only == only;
        if let Some(way) = self.ways.iter_mut().find(same) {
            way.written_to.push(to);
            return way.outside;
        }
        let outside = Addr::new(self.ip, self.next_port);
        self.next_port += 1;
        self.ways.push(Way {
            inside,
            only,
            outside,
            written_to: vec![to],
        });
        outside
    }

    /// A letter comes in. It passes only if we have written there first.
    pub fn back(&self, from: Addr, outside: Addr) -> Option<Addr> {
        let way = self.ways.iter().find(|way| way.outside == outside)?;
        way.written_to.contains(&from).then_some(way.inside)
    }
}

/// Two members, each behind a router, and a friend whom both can reach.
/// Tells the story, and says whether the two have met.
pub fn meet(strict: [bool; 2], mut tell: impl FnMut(String)) -> bool {
    let friend: Addr = "203.0.113.9:7000".parse().unwrap();
    let ben: Addr = "192.168.1.20:7000".parse().unwrap();
    let you: Addr = "192.168.1.33:7000".parse().unwrap();
    let mut bens = Router::new([198, 51, 100, 4], strict[0]);
    let mut yours = Router::new([203, 0, 113, 77], strict[1]);

    let ben_seen = bens.out(ben, friend);
    let you_seen = yours.out(you, friend);
    tell(format!("the friend sees Ben at {ben_seen}"));
    tell(format!("the friend sees you at {you_seen}"));

    let from = yours.out(you, ben_seen);
    let first = bens.back(from, ben_seen).is_some();
    tell(format!("you knock at Ben's door:     {}", said(first)));
    let from = bens.out(ben, you_seen);
    let second = yours.back(from, you_seen).is_some();
    tell(format!("Ben knocks at your door:     {}", said(second)));
    let from = yours.out(you, ben_seen);
    let third = bens.back(from, ben_seen).is_some();
    tell(format!("you knock once more:         {}", said(third)));
    second && third
}

fn said(passed: bool) -> &'static str {
    if passed { "it opens" } else { "it stays shut" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn friendly_routers_meet_and_strict_ones_do_not() {
        let quiet = |_| ();
        assert!(meet([false, false], quiet));
        assert!(!meet([true, true], quiet));
        assert!(!meet([false, true], quiet));
    }
}
