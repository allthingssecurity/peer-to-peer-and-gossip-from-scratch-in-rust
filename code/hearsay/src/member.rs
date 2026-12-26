//! One member of the village: the board, the others, and good manners.
use crate::board::{Board, Card};
use crate::crew::{Crew, ROUND};
use crate::dice::Dice;
use crate::letter::Letter;
use crate::pretend::Addr;
use crate::purse::Purses;
use crate::seal::{self, Keys};

/// How many others hear of a new card at once, and how often we tell it.
const TELL: usize = 3;
/// How many bytes of titles go into one list.
const ROOM: usize = 700;
/// How many cards we send at most, when somebody lacks them.
const PAGE: usize = 15;
const LONGEST: usize = 300;

pub struct Member {
    pub board: Board,
    pub crew: Crew,
    /// Cards that were refused.
    pub refused: usize,
    dice: Dice,
    keys: Keys,
    written: u32,
    /// Fresh cards, and in how many more rounds we tell them.
    fresh: Vec<(String, u8)>,
    purses: Purses,
}

type Out = Vec<(Addr, Letter)>;

impl Member {
    pub fn new(me: Addr, secret: [u8; 32], seed: u64) -> Self {
        Member {
            board: Board::default(),
            crew: Crew::new(me),
            refused: 0,
            dice: Dice(seed),
            keys: Keys::new(secret),
            written: 0,
            fresh: vec![],
            purses: Purses::default(),
        }
    }

    pub fn name(&self) -> String {
        self.keys.name()
    }

    /// Puts up a card of our own. `None` takes it down. Each key seals only
    /// once, so after 255 cards this member needs a new name.
    pub fn pin(&mut self, title: &str, text: Option<&str>) -> bool {
        let size = title.len() + text.map_or(0, |text| text.len());
        if self.written == 255 || size > LONGEST {
            return false;
        }
        self.written += 1;
        let mut card = Card {
            title: format!("{}: {title}", self.name()),
            number: self.written,
            text: text.map(|text| text.to_string()),
            seal: vec![],
        };
        self.keys.seal(&mut card);
        self.fresh.push((card.title.clone(), 3));
        self.board.put(card)
    }

    /// Called ten times a second.
    pub fn tick(&mut self, now: u64) -> Out {
        let mut out: Out = vec![];
        for (to, talk) in self.crew.tick(now, &mut self.dice) {
            out.push((to, Letter::Crew(talk)));
        }
        let others = self.crew.here();
        for (title, times) in &mut self.fresh {
            *times -= 1;
            for _ in 0..TELL {
                if let Some(to) = self.dice.pick(&others) {
                    out.push((
                        to,
                        Letter::Card(self.board.cards[title].clone()),
                    ));
                }
            }
        }
        self.fresh.retain(|(_, times)| *times > 0);
        if now.is_multiple_of(ROUND)
            && let Some(to) = self.dice.pick(&others)
        {
            out.push((to, self.list()));
        }
        out
    }

    /// One page of our board, from a title picked by chance.
    fn list(&mut self) -> Letter {
        let titles: Vec<&String> = self.board.cards.keys().collect();
        // Often from the very beginning, so that the first ones get a turn.
        let start = self.dice.below(titles.len() + PAGE).checked_sub(PAGE);
        let from = start.map_or(String::new(), |i| titles[i].clone());
        let (mut cards, mut until, mut room) = (vec![], None, ROOM);
        for (title, card) in self.board.cards.range(from.clone()..) {
            if title.len() + 8 > room {
                until = Some(title.clone());
                break;
            }
            room -= title.len() + 8;
            cards.push((title.clone(), card.number));
        }
        Letter::List { from, until, cards }
    }

    pub fn hear(&mut self, from: Addr, letter: Letter, now: u64) -> Out {
        if !self.purses.pay(from, now) {
            return vec![];
        }
        match letter {
            Letter::Crew(talk) => {
                let answers = self.crew.hear(from, talk, now, &mut self.dice);
                let wrap = |(to, talk)| (to, Letter::Crew(talk));
                answers.into_iter().map(wrap).collect()
            }
            Letter::Card(card) => {
                self.take(card);
                vec![]
            }
            Letter::Ask(titles) => {
                let ours =
                    titles.iter().filter_map(|t| self.board.cards.get(t));
                let cards = ours.take(PAGE).cloned();
                cards.map(|card| (from, Letter::Card(card))).collect()
            }
            Letter::List {
                from: first,
                until,
                cards,
            } => self.compare(from, first, until, cards),
        }
    }

    /// A card from somebody else goes up only if its seal is right.
    fn take(&mut self, card: Card) {
        let ours = self.board.cards.get(&card.title).map_or(0, |c| c.number);
        if card.number <= ours {
            return;
        }
        let size = card.title.len() + card.text.as_ref().map_or(0, |t| t.len());
        if size > LONGEST + 40 || !seal::fits(&card) {
            self.refused += 1;
            return;
        }
        self.fresh.push((card.title.clone(), 3));
        self.board.put(card);
    }

    /// Sends what the other lacks, and asks for what we lack.
    fn compare(
        &self,
        other: Addr,
        from: String,
        until: Option<String>,
        cards: Vec<(String, u32)>,
    ) -> Out {
        let number = |title: &String| {
            self.board.cards.get(title).map_or(0, |card| card.number)
        };
        let lacking = cards.iter().filter(|(t, theirs)| number(t) < *theirs);
        let ask: Vec<String> = lacking.map(|(t, _)| t.clone()).collect();
        let mut out: Out = vec![];
        for (title, card) in self.board.cards.range(from..) {
            if until.as_ref().is_some_and(|until| title >= until) {
                break;
            }
            let theirs = cards.iter().find(|(t, _)| t == title);
            if theirs.map_or(0, |t| t.1) < card.number && out.len() < PAGE {
                out.push((other, Letter::Card(card.clone())));
            }
        }
        if !ask.is_empty() {
            out.push((other, Letter::Ask(ask)));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pretend::{Post, house, number};

    fn run(
        all: &mut [Member],
        off: &[usize],
        post: &mut Post<Letter>,
        to: u64,
    ) {
        while post.now < to {
            let now = post.now;
            for i in (0..all.len()).filter(|i| !off.contains(i)) {
                for (to, letter) in all[i].tick(now) {
                    post.send(house(i), to, letter);
                }
            }
            while let Some((from, to, letter)) = post.next(now + 100) {
                let i = number(to);
                if !off.contains(&i) {
                    for (to, answer) in all[i].hear(from, letter, post.now) {
                        post.send(house(i), to, answer);
                    }
                }
            }
        }
    }

    #[test]
    fn the_board_survives_half_of_the_village() {
        let new = |i| Member::new(house(i), [i as u8; 32], i as u64);
        let mut all: Vec<Member> = (0..12).map(new).collect();
        let mut post = Post::new(20, 1);
        for member in &mut all[1..] {
            member.crew.door = Some(house(0));
        }
        run(&mut all, &[], &mut post, 20_000);
        // More cards than fit on one page.
        for i in 0..40 {
            assert!(all[i % 12].pin(&format!("card {i}"), Some("text")));
        }
        run(&mut all, &[], &mut post, 60_000);
        assert!(all.iter().all(|m| m.board.cards.len() == 40));
        let off = [0, 1, 2, 3, 4, 5];
        all[7].pin("card 7", None);
        run(&mut all, &off, &mut post, 100_000);
        assert!(all[6..].iter().all(|m| m.board.show().len() == 39));
        assert!(all[6..].iter().all(|m| m.crew.here().len() == 5));
        run(&mut all, &[], &mut post, 200_000);
        assert!(all.iter().all(|m| m.board.show().len() == 39));
        assert!(all.iter().all(|m| m.crew.here().len() == 11));
        assert!(all.iter().all(|m| m.refused == 0));
    }

    #[test]
    fn a_changed_card_is_refused() {
        let mut ben = Member::new(house(1), [1; 32], 1);
        let mut you = Member::new(house(2), [2; 32], 2);
        ben.pin("Bread", Some("on Saturday"));
        let mut card = ben.board.cards.values().next().unwrap().clone();
        card.text = Some("on Sunday".into());
        you.hear(house(1), Letter::Card(card), 0);
        assert_eq!((you.board.cards.len(), you.refused), (0, 1));
    }

    #[test]
    fn each_list_fits_and_each_card_has_its_turn() {
        let mut ben = Member::new(house(1), [1; 32], 1);
        for i in 0..40 {
            assert!(ben.pin(&format!("{i:0250}"), Some("text")));
        }
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..400 {
            let list = ben.list();
            assert!(crate::letter::write(&list).len() < 1400);
            let Letter::List { cards, .. } = list else {
                panic!()
            };
            seen.extend(cards);
        }
        assert_eq!(seen.len(), 40);
    }
}
