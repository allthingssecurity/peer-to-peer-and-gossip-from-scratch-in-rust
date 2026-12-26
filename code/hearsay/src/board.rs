//! The notice board: cards, and which of two is the newer one.
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub title: String,
    /// 1 for the first card, and one more with each change.
    pub number: u32,
    /// `None` means that the card was taken down.
    pub text: Option<String>,
    /// Empty until chapter 9.
    pub seal: Vec<u8>,
}

#[derive(Clone, Default)]
pub struct Board {
    pub cards: BTreeMap<String, Card>,
}

impl Board {
    /// Puts up a card if it is newer than ours. Says whether it was.
    pub fn put(&mut self, card: Card) -> bool {
        let newer = match self.cards.get(&card.title) {
            Some(ours) => (card.number, &card.text) > (ours.number, &ours.text),
            None => true,
        };
        if newer {
            self.cards.insert(card.title.clone(), card);
        }
        newer
    }

    /// Writes a new card, or changes the old one.
    pub fn write(&mut self, title: &str, text: Option<&str>) {
        let number = self.cards.get(title).map_or(0, |card| card.number);
        self.put(Card {
            title: title.to_string(),
            number: number + 1,
            text: text.map(|t| t.to_string()),
            seal: vec![],
        });
    }

    /// Two boards compare notes. Afterwards they are the same.
    pub fn compare(&mut self, other: &mut Board) {
        for card in self.cards.values() {
            other.put(card.clone());
        }
        for card in other.cards.values() {
            self.put(card.clone());
        }
    }

    /// What a visitor sees: cards that are up.
    pub fn show(&self) -> Vec<String> {
        let line = |card: &Card| {
            let text = card.text.as_ref()?;
            Some(format!("{}: {text}  (number {})", card.title, card.number))
        };
        self.cards.values().filter_map(line).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_stays_down() {
        let (mut ours, mut late) = (Board::default(), Board::default());
        ours.write("Fair", Some("Sunday"));
        ours.compare(&mut late);
        ours.write("Fair", None);
        ours.compare(&mut late);
        assert!(ours.show().is_empty() && late.show().is_empty());
    }

    #[test]
    fn all_orders_end_the_same() {
        let mut boards = vec![Board::default(); 3];
        for (i, text) in ["ten", "eleven", "noon"].iter().enumerate() {
            boards[i].write("Fair", Some(text));
        }
        boards[1].write("Fair", None);
        for order in [[0, 1, 2], [2, 1, 0], [1, 2, 0], [0, 2, 1]] {
            let mut all = Board::default();
            for i in order {
                all.compare(&mut boards[i].clone());
            }
            assert_eq!(all.cards["Fair"].text, None);
            assert_eq!(all.cards["Fair"].number, 2);
        }
    }
}
