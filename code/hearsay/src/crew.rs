//! Who is in the village, and who is still there?
use crate::dice::Dice;
use crate::pretend::Addr;
use std::collections::BTreeMap;

/// Everybody looks after one other in each round.
pub const ROUND: u64 = 1000;
/// Without an answer for so long, we ask others to look.
const PATIENCE: u64 = 300;
/// Who is doubted has so long to say "I'm here".
const DOUBT: u64 = 5000;
/// How often each piece of news is passed on.
const TIMES: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum State {
    Here,
    Doubted,
    Gone,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct News {
    pub who: Addr,
    /// How often this member has said "I'm still here".
    pub count: u32,
    pub state: State,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Hello,
    Welcome,
    Look(u32),
    Fine(u32),
    PleaseLook(u32, Addr),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Talk {
    pub kind: Kind,
    pub news: Vec<News>,
}

struct Entry {
    news: News,
    since: u64,
}

struct Check {
    who: Addr,
    number: u32,
    began: u64,
    asked: bool,
}

pub struct Crew {
    pub me: Addr,
    /// Where we knock as long as we know nobody.
    pub door: Option<Addr>,
    pub helpers: usize,
    /// Everything that we have learned, for the diary.
    pub diary: Vec<(u64, News)>,
    count: u32,
    list: BTreeMap<Addr, Entry>,
    hot: Vec<(News, u8)>,
    order: Vec<Addr>,
    check: Option<Check>,
    favours: Vec<(u32, Addr, u32)>,
    numbers: u32,
}

impl Crew {
    pub fn new(me: Addr) -> Self {
        Crew {
            me,
            door: None,
            helpers: 3,
            diary: vec![],
            count: 0,
            list: BTreeMap::new(),
            hot: vec![],
            order: vec![],
            check: None,
            favours: vec![],
            numbers: 0,
        }
    }

    /// Everybody whom we know, apart from those who are gone.
    pub fn here(&self) -> Vec<Addr> {
        self.with(|state| state != State::Gone)
    }

    fn with(&self, wanted: impl Fn(State) -> bool) -> Vec<Addr> {
        let entries = self.list.values().map(|entry| entry.news);
        entries.filter(|n| wanted(n.state)).map(|n| n.who).collect()
    }

    /// A letter with some news on the back.
    pub fn talk(&mut self, to: Addr, kind: Kind, dice: &mut Dice) -> Talk {
        let me = News {
            who: self.me,
            count: self.count,
            state: State::Here,
        };
        let mut news = vec![me];
        // Has the reader been given up? Then they should hear of it.
        news.extend(self.list.get(&to).map(|entry| entry.news));
        for (hot, times) in self.hot.iter_mut().rev().take(10) {
            news.push(*hot);
            *times -= 1;
        }
        self.hot.retain(|(_, times)| *times > 0);
        // And some members picked by chance. A newcomer gets many.
        let some = if kind == Kind::Welcome { 60 } else { 6 };
        let known: Vec<News> = self.list.values().map(|e| e.news).collect();
        news.extend((0..some).filter_map(|_| dice.pick(&known)));
        Talk { kind, news }
    }

    /// Takes in a piece of news, if it is newer than what we have.
    fn learn(&mut self, news: News, now: u64) {
        if news.who == self.me {
            if news.state != State::Here && news.count >= self.count {
                self.count = news.count.saturating_add(1);
            }
            return;
        }
        let old = self.list.get(&news.who).map(|entry| entry.news);
        let newer = match old {
            Some(old) => (news.count, news.state) > (old.count, old.state),
            None => news.state != State::Gone,
        };
        if newer {
            self.list.insert(news.who, Entry { news, since: now });
            self.hot.retain(|(hot, _)| hot.who != news.who);
            self.hot.push((news, TIMES));
            self.diary.push((now, news));
        }
    }

    pub fn hear(
        &mut self,
        from: Addr,
        talk: Talk,
        now: u64,
        dice: &mut Dice,
    ) -> Vec<(Addr, Talk)> {
        for news in talk.news {
            self.learn(news, now);
        }
        let (to, kind) = match talk.kind {
            Kind::Hello => (from, Kind::Welcome),
            Kind::Welcome => return vec![],
            Kind::Look(number) => (from, Kind::Fine(number)),
            Kind::PleaseLook(number, who) => {
                self.numbers += 1;
                self.favours.push((self.numbers, from, number));
                (who, Kind::Look(self.numbers))
            }
            Kind::Fine(number) => {
                if self.check.as_ref().is_some_and(|c| c.number == number) {
                    self.check = None;
                }
                let favour = self.favours.iter().position(|f| f.0 == number);
                let Some(place) = favour else { return vec![] };
                let (_, friend, theirs) = self.favours.remove(place);
                (friend, Kind::Fine(theirs))
            }
        };
        vec![(to, self.talk(to, kind, dice))]
    }

    /// Called ten times a second.
    pub fn tick(&mut self, now: u64, dice: &mut Dice) -> Vec<(Addr, Talk)> {
        let mut out = vec![];
        self.give_up(now);
        if let Some(check) = &mut self.check {
            let waited = now - check.began;
            if waited >= PATIENCE && !check.asked {
                check.asked = true;
                let (who, number) = (check.who, check.number);
                let mut others = self.with(|state| state == State::Here);
                others.retain(|other| *other != who);
                for _ in 0..self.helpers.min(others.len()) {
                    let other = others.swap_remove(dice.below(others.len()));
                    let kind = Kind::PleaseLook(number, who);
                    out.push((other, self.talk(other, kind, dice)));
                }
                return out;
            }
            if waited < ROUND {
                return out;
            }
            let who = check.who;
            self.check = None;
            self.doubt(who, now);
            // Tell them to their face, so that they can answer.
            out.push((who, self.talk(who, Kind::Hello, dice)));
        }
        if now.is_multiple_of(ROUND) {
            self.favours.truncate(100);
            if let Some(who) = self.whose_turn(dice) {
                self.numbers += 1;
                self.check = Some(Check {
                    who,
                    number: self.numbers,
                    began: now,
                    asked: false,
                });
                let kind = Kind::Look(self.numbers);
                out.push((who, self.talk(who, kind, dice)));
            }
            // Alone? Then we knock at the first door, until we are heard.
            if let (true, Some(door)) = (self.list.is_empty(), self.door) {
                out.push((door, self.talk(door, Kind::Hello, dice)));
            }
            // Now and then we knock at a door that was given up.
            let gone = self.with(|state| state == State::Gone);
            if dice.percent(20)
                && let Some(who) = dice.pick(&gone)
            {
                out.push((who, self.talk(who, Kind::Hello, dice)));
            }
        }
        out
    }

    /// Goes round the village in a mixed order, so nobody is forgotten.
    fn whose_turn(&mut self, dice: &mut Dice) -> Option<Addr> {
        if self.order.is_empty() {
            self.order = self.here();
            for i in (1..self.order.len()).rev() {
                self.order.swap(i, dice.below(i + 1));
            }
        }
        self.order.pop()
    }

    fn doubt(&mut self, who: Addr, now: u64) {
        if let Some(entry) = self.list.get(&who) {
            let state = State::Doubted;
            self.learn(
                News {
                    state,
                    ..entry.news
                },
                now,
            );
        }
    }

    fn give_up(&mut self, now: u64) {
        let late = |e: &&Entry| {
            e.news.state == State::Doubted && now >= e.since + DOUBT
        };
        let late: Vec<News> =
            self.list.values().filter(late).map(|e| e.news).collect();
        for news in late {
            let state = State::Gone;
            self.learn(News { state, ..news }, now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pretend::house;
    use crate::watch::Watch;

    #[test]
    fn who_is_switched_off_is_given_up_and_can_return() {
        let mut watch = Watch::new(20, 0, 3, 1);
        watch.run(20_000);
        assert!(watch.crews.iter().all(|c| c.here().len() == 19));
        watch.off[7] = true;
        watch.run(40_000);
        let gone = |w: &Watch| {
            (0..20)
                .filter(|i| *i != 7)
                .all(|i| w.crews[i].here().len() == 18)
        };
        assert!(gone(&watch));
        watch.off[7] = false;
        watch.run(80_000);
        assert!(watch.crews.iter().all(|c| c.here().len() == 19));
    }

    #[test]
    fn the_largest_number_does_no_harm() {
        let mut crew = Crew::new(house(0));
        let lie = News {
            who: crew.me,
            count: u32::MAX,
            state: State::Gone,
        };
        crew.learn(lie, 0);
        assert_eq!(crew.count, u32::MAX);
    }
}
