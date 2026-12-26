//! Everybody may talk, but nobody may drown out the others.
use crate::pretend::Addr;
use std::collections::HashMap;

const FULL: u64 = 60;
const EACH_SECOND: u64 = 30;

/// For each sender: how many letters are left, and since when.
#[derive(Default)]
pub struct Purses(HashMap<Addr, (u64, u64)>);

impl Purses {
    /// May this sender have one more letter read?
    pub fn pay(&mut self, from: Addr, now: u64) -> bool {
        if self.0.len() > 10_000 {
            self.0.clear();
        }
        let (left, since) = self.0.entry(from).or_insert((FULL, now));
        let coins = (now - *since) * EACH_SECOND / 1000;
        if coins > 0 {
            *left = (*left + coins).min(FULL);
            *since = now;
        }
        let pays = *left > 0;
        *left -= pays as u64;
        pays
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pretend::house;

    #[test]
    fn a_flood_runs_dry_and_a_neighbour_does_not() {
        let mut purses = Purses::default();
        let read = (0..1000).filter(|_| purses.pay(house(1), 0)).count();
        assert_eq!(read, 60);
        assert!(purses.pay(house(2), 0));
        let read = (0..1000).filter(|_| purses.pay(house(1), 1000)).count();
        assert_eq!(read, 30);
    }
}
