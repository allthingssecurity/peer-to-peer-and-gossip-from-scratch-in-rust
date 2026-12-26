//! Finding one thing among very many members.
use crate::dice::Dice;

/// How far apart are two numbers? Every bit that differs counts.
pub fn distance(a: u64, b: u64) -> u64 {
    a ^ b
}

pub struct Valley {
    /// All members, sorted by their number.
    pub members: Vec<u64>,
    /// For each member, the few others whom they know.
    pub books: Vec<Vec<u64>>,
    pub off: Vec<bool>,
}

impl Valley {
    pub fn new(members: usize, dice: &mut Dice) -> Self {
        let mut all: Vec<u64> = (0..members).map(|_| dice.roll()).collect();
        all.sort();
        let books = all.iter().map(|me| book(*me, &all, dice)).collect();
        let off = vec![false; members];
        Valley {
            members: all,
            books,
            off,
        }
    }

    /// Asks one member: whom do you know who is nearest to `wanted`?
    /// Nobody answers if the member is switched off.
    fn ask(&self, member: u64, wanted: u64) -> Option<Vec<u64>> {
        let place = self.members.binary_search(&member).ok()?;
        let mut known = self.books[place].clone();
        known.sort_by_key(|other| distance(*other, wanted));
        known.truncate(PAGE);
        (!self.off[place]).then_some(known)
    }

    /// Looks for the member nearest to `wanted`. Also gives back whom we
    /// asked on the way, and whether they answered.
    pub fn find(&self, start: u64, wanted: u64) -> (u64, Vec<(u64, bool)>) {
        let mut near = vec![start];
        let mut asked: Vec<(u64, bool)> = vec![];
        loop {
            let done = |m: &u64| asked.iter().any(|(a, _)| a == m);
            let Some(next) = near.iter().take(PAGE).copied().find(|m| !done(m))
            else {
                return (near[0], asked);
            };
            let answer = self.ask(next, wanted);
            asked.push((next, answer.is_some()));
            match answer {
                Some(names) => near.extend(names),
                None => near.retain(|member| *member != next),
            }
            near.retain(|m| !asked.contains(&(*m, false)));
            near.sort_by_key(|member| distance(*member, wanted));
            near.dedup();
        }
    }

    /// The three who keep a copy: those nearest to its number.
    pub fn keepers(&self, wanted: u64) -> Vec<u64> {
        let mut all = self.members.clone();
        all.select_nth_unstable_by_key(3, |m| distance(*m, wanted));
        all[..3].to_vec()
    }

    /// The nearest member who is switched on, as only we can see it.
    pub fn nearest(&self, wanted: u64) -> u64 {
        let all = self.members.iter().zip(&self.off);
        let on = all.filter(|(_, off)| !**off).map(|(member, _)| *member);
        on.min_by_key(|m| distance(*m, wanted)).unwrap()
    }
}

/// A page for each distance: half of the valley, a quarter, an eighth, and
/// so on. On each page there are at most `PAGE` names.
const PAGE: usize = 8;

fn book(me: u64, all: &[u64], dice: &mut Dice) -> Vec<u64> {
    let mut book = vec![];
    for bit in (0..64).rev() {
        // Numbers that are like mine at the front, and differ at this bit.
        let first = (me ^ (1 << bit)) >> bit << bit;
        let last = first | ((1 << bit) - 1);
        let from = all.partition_point(|m| *m < first);
        let to = all.partition_point(|m| *m <= last);
        let page = &all[from..to];
        if page.len() <= PAGE {
            book.extend(page);
        } else {
            book.extend((0..PAGE).filter_map(|_| dice.pick(page)));
        }
    }
    book.sort();
    book.dedup();
    book
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_is_found() {
        let mut dice = Dice(1);
        let valley = Valley::new(2000, &mut dice);
        for _ in 0..200 {
            let start = valley.members[dice.below(2000)];
            let wanted = dice.roll();
            let (found, asked) = valley.find(start, wanted);
            assert_eq!(found, valley.nearest(wanted));
            assert!(asked.len() < 30);
        }
    }
}
