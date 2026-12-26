//! Seals made of nothing but fingerprints.
use crate::board::Card;
use crate::sha256::sha256;

/// Half a fingerprint is long enough here, and keeps the seal short.
type Half = [u8; 16];
/// 32 steps for the text, and 2 for the check number.
const ROPES: usize = 34;
const LENGTH: u8 = 255;
/// 256 keys: eight rounds of a knockout.
const ROUNDS: usize = 8;

fn half(parts: &[&[u8]]) -> Half {
    let print = sha256(&parts.concat());
    print[..16].try_into().unwrap()
}

/// Walks along a rope, one fingerprint after the other.
fn walk(mut at: Half, place: [u8; 2], from: u8, to: u8) -> Half {
    for step in from..to {
        at = half(&[&place, &[step], &at]);
    }
    at
}

/// How far to walk on each rope for this card.
fn steps(card: &Card) -> Vec<u8> {
    let text = card.text.as_deref();
    let words = [
        &[text.is_some() as u8][..],
        &card.number.to_be_bytes(),
        &(card.title.len() as u32).to_be_bytes(),
        card.title.as_bytes(),
        text.unwrap_or("").as_bytes(),
    ];
    let mut steps = sha256(&words.concat()).to_vec();
    let rest: u16 = steps.iter().map(|s| (LENGTH - s) as u16).sum();
    steps.extend(rest.to_be_bytes());
    steps
}

pub struct Keys {
    secret: [u8; 32],
    /// All rounds of the knockout. The last one has only the winner.
    rounds: Vec<Vec<Half>>,
}

impl Keys {
    pub fn new(secret: [u8; 32]) -> Self {
        let mut keys = Keys {
            secret,
            rounds: vec![],
        };
        let mut row: Vec<Half> = (0..=255).map(|n| keys.public(n)).collect();
        while row.len() > 1 {
            let next = row.chunks(2).map(|pair| half(&[&pair[0], &pair[1]]));
            let next = next.collect();
            keys.rounds.push(std::mem::replace(&mut row, next));
        }
        keys.rounds.push(row);
        keys
    }

    /// The name that all 256 keys share.
    pub fn name(&self) -> String {
        crate::hex(&self.rounds[ROUNDS][0])
    }

    fn start(&self, key: u8, rope: u8) -> Half {
        half(&[&self.secret, &[key, rope]])
    }

    fn public(&self, key: u8) -> Half {
        let end = |rope| walk(self.start(key, rope), [key, rope], 0, LENGTH);
        let ends: Vec<Half> = (0..ROPES as u8).map(end).collect();
        half(&[ends.as_flattened()])
    }

    /// Seals a card with the key that has the card's number.
    pub fn seal(&self, card: &mut Card) {
        let key = card.number as u8;
        card.seal.clear();
        for (rope, step) in steps(card).into_iter().enumerate() {
            let rope = rope as u8;
            let at = walk(self.start(key, rope), [key, rope], 0, step);
            card.seal.extend(at);
        }
        let mut place = key as usize;
        for round in &self.rounds[..ROUNDS] {
            card.seal.extend(round[place ^ 1]);
            place /= 2;
        }
    }
}

/// Is the seal right, and does the title begin with the sealer's name?
pub fn fits(card: &Card) -> bool {
    let (halves, rest) = card.seal.as_chunks::<16>();
    if halves.len() != ROPES + ROUNDS || !rest.is_empty() || card.number > 255 {
        return false;
    }
    let key = card.number as u8;
    let (ropes, others) = halves.split_at(ROPES);
    let mut ends = vec![];
    for (rope, step) in steps(card).into_iter().enumerate() {
        ends.extend(walk(ropes[rope], [key, rope as u8], step, LENGTH));
    }
    let mut at = half(&[&ends]);
    let mut place = key as usize;
    for other in others {
        let pair = if place.is_multiple_of(2) {
            [&at, other]
        } else {
            [other, &at]
        };
        at = half(&[pair[0], pair[1]]);
        place /= 2;
    }
    card.title.split(": ").next() == Some(&crate::hex(&at))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sealed(number: u32) -> Card {
        let keys = Keys::new([7; 32]);
        let mut card = Card {
            title: format!("{}: Bread", keys.name()),
            number,
            text: Some("on Saturday".into()),
            seal: vec![],
        };
        keys.seal(&mut card);
        card
    }

    #[test]
    fn a_seal_fits_only_its_own_card() {
        for number in [1, 2, 200, 255] {
            assert!(fits(&sealed(number)));
        }
        let card = sealed(3);
        let text = Some("on Sunday".to_string());
        assert!(!fits(&Card {
            text,
            ..card.clone()
        }));
        assert!(!fits(&Card {
            number: 4,
            ..card.clone()
        }));
        assert!(!fits(&Card {
            text: None,
            ..card.clone()
        }));
        let title = format!("{}: Bread", "0".repeat(32));
        assert!(!fits(&Card {
            title,
            ..card.clone()
        }));
        for i in 0..card.seal.len() {
            let mut seal = card.seal.clone();
            seal[i] ^= 1;
            assert!(!fits(&Card {
                seal,
                ..card.clone()
            }));
        }
    }
}
