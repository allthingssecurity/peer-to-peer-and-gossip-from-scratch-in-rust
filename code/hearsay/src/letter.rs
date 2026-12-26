//! What members write to each other, and how it becomes bytes.
use crate::board::Card;
use crate::crew::{Kind, News, State, Talk};
use crate::pretend::Addr;

#[derive(Clone, Debug, PartialEq)]
pub enum Letter {
    /// Looking after each other.
    Crew(Talk),
    /// "From this title on, up to that one, I have these cards."
    List {
        from: String,
        until: Option<String>,
        cards: Vec<(String, u32)>,
    },
    /// "Please send me these."
    Ask(Vec<String>),
    Card(Card),
}

pub fn write(letter: &Letter) -> Vec<u8> {
    let mut out = Pen(vec![]);
    match letter {
        Letter::Crew(talk) => {
            let (kind, number, who) = match talk.kind {
                Kind::Hello => (10, 0, None),
                Kind::Welcome => (14, 0, None),
                Kind::Look(number) => (11, number, None),
                Kind::Fine(number) => (12, number, None),
                Kind::PleaseLook(number, who) => (13, number, Some(who)),
            };
            out.byte(kind);
            out.number(number);
            who.iter().for_each(|who| out.address(*who));
            out.byte(talk.news.len() as u8);
            for news in &talk.news {
                out.address(news.who);
                out.number(news.count);
                out.byte(news.state as u8);
            }
        }
        Letter::List { from, until, cards } => {
            out.byte(20);
            out.text(from);
            out.byte(until.is_some() as u8);
            until.iter().for_each(|until| out.text(until));
            out.byte(cards.len() as u8);
            for (title, number) in cards {
                out.text(title);
                out.number(*number);
            }
        }
        Letter::Ask(titles) => {
            out.byte(21);
            out.byte(titles.len() as u8);
            titles.iter().for_each(|title| out.text(title));
        }
        Letter::Card(card) => {
            out.byte(22);
            out.text(&card.title);
            out.number(card.number);
            out.byte(card.text.is_some() as u8);
            card.text.iter().for_each(|text| out.text(text));
            out.0.extend(&card.seal);
        }
    }
    out.0
}

/// `None` if the bytes are not a letter. Then we throw them away.
pub fn read(bytes: &[u8]) -> Option<Letter> {
    let mut eye = Eye(bytes);
    let letter = match eye.byte()? {
        kind @ 10..=14 => {
            let number = eye.number()?;
            let kind = match kind {
                10 => Kind::Hello,
                11 => Kind::Look(number),
                12 => Kind::Fine(number),
                14 => Kind::Welcome,
                _ => Kind::PleaseLook(number, eye.address()?),
            };
            let news = eye.many(|eye| {
                let (who, count) = (eye.address()?, eye.number()?);
                let state = match eye.byte()? {
                    0 => State::Here,
                    1 => State::Doubted,
                    2 => State::Gone,
                    _ => return None,
                };
                Some(News { who, count, state })
            })?;
            Letter::Crew(Talk { kind, news })
        }
        20 => Letter::List {
            from: eye.text()?,
            until: eye.maybe()?,
            cards: eye.many(|eye| Some((eye.text()?, eye.number()?)))?,
        },
        21 => Letter::Ask(eye.many(|eye| eye.text())?),
        22 => Letter::Card(Card {
            title: eye.text()?,
            number: eye.number()?,
            text: eye.maybe()?,
            seal: std::mem::take(&mut eye.0).to_vec(),
        }),
        _ => return None,
    };
    eye.0.is_empty().then_some(letter)
}

/// Writes one thing after the other.
struct Pen(Vec<u8>);

impl Pen {
    fn byte(&mut self, byte: u8) {
        self.0.push(byte);
    }

    fn number(&mut self, number: u32) {
        self.0.extend(number.to_be_bytes());
    }

    fn text(&mut self, text: &str) {
        self.0.extend((text.len() as u16).to_be_bytes());
        self.0.extend(text.as_bytes());
    }

    fn address(&mut self, addr: Addr) {
        if let std::net::IpAddr::V4(ip) = addr.ip() {
            self.0.extend(ip.octets());
            self.0.extend(addr.port().to_be_bytes());
        }
    }
}

/// Reads one thing after the other. Each step may find that there is
/// nothing left, and then it gives back `None`.
struct Eye<'a>(&'a [u8]);

impl<'a> Eye<'a> {
    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let (now, rest) = self.0.split_at_checked(count)?;
        self.0 = rest;
        Some(now)
    }

    fn byte(&mut self) -> Option<u8> {
        self.take(1).map(|bytes| bytes[0])
    }

    fn number(&mut self) -> Option<u32> {
        self.take(4)?.try_into().ok().map(u32::from_be_bytes)
    }

    fn text(&mut self) -> Option<String> {
        let size = u16::from_be_bytes(self.take(2)?.try_into().ok()?);
        String::from_utf8(self.take(size as usize)?.to_vec()).ok()
    }

    fn maybe(&mut self) -> Option<Option<String>> {
        match self.byte()? {
            0 => Some(None),
            1 => self.text().map(Some),
            _ => None,
        }
    }

    fn address(&mut self) -> Option<Addr> {
        let ip: [u8; 4] = self.take(4)?.try_into().ok()?;
        let port = u16::from_be_bytes(self.take(2)?.try_into().ok()?);
        Some(Addr::from((ip, port)))
    }

    fn many<T>(
        &mut self,
        mut one: impl FnMut(&mut Self) -> Option<T>,
    ) -> Option<Vec<T>> {
        (0..self.byte()?).map(|_| one(self)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dice::Dice;
    use crate::pretend::house;

    fn examples() -> Vec<Letter> {
        let news = News {
            who: house(300),
            count: 7,
            state: State::Doubted,
        };
        let talk = |kind| {
            let news = vec![news; 3];
            Letter::Crew(Talk { kind, news })
        };
        vec![
            talk(Kind::Hello),
            talk(Kind::Look(9)),
            talk(Kind::Welcome),
            talk(Kind::PleaseLook(9, house(4))),
            Letter::List {
                from: "a".into(),
                until: Some("k".into()),
                cards: vec![("Bread".into(), 2), ("Fair".into(), 1)],
            },
            Letter::Ask(vec!["Bread".into()]),
            Letter::Card(Card {
                title: "Bread".into(),
                number: 3,
                text: None,
                seal: vec![5; 672],
            }),
        ]
    }

    #[test]
    fn what_is_written_can_be_read() {
        for letter in examples() {
            assert_eq!(read(&write(&letter)), Some(letter));
        }
    }

    #[test]
    fn rubbish_does_no_harm() {
        let mut dice = Dice(1);
        for letter in examples() {
            let bytes = write(&letter);
            for end in 0..bytes.len().min(200) {
                read(&bytes[..end]);
            }
            for _ in 0..5000 {
                let mut wrong = bytes.clone();
                let place = dice.below(wrong.len());
                wrong[place] = dice.roll() as u8;
                read(&wrong);
            }
        }
        for _ in 0..50_000 {
            let size = dice.below(60);
            let noise: Vec<u8> = (0..size).map(|_| dice.roll() as u8).collect();
            read(&noise);
        }
    }
}
