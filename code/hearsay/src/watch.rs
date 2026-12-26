//! A pretend village that only looks after its members.
use crate::crew::{Crew, State, Talk};
use crate::pretend::{Post, house, number};

pub struct Watch {
    pub crews: Vec<Crew>,
    pub off: Vec<bool>,
    pub post: Post<Talk>,
}

impl Watch {
    pub fn new(members: usize, lose: usize, helpers: usize, seed: u64) -> Self {
        let mut watch = Watch {
            crews: (0..members).map(|i| Crew::new(house(i))).collect(),
            off: vec![false; members],
            post: Post::new(lose, seed),
        };
        for (i, crew) in watch.crews.iter_mut().enumerate() {
            crew.helpers = helpers;
            // In the beginning, everybody knows only the door of member 0.
            crew.door = (i > 0).then_some(house(0));
        }
        watch
    }

    /// Lets time go by, until the pretend clock says `until`.
    pub fn run(&mut self, until: u64) {
        while self.post.now < until {
            let now = self.post.now;
            for i in (0..self.crews.len()).filter(|i| !self.off[*i]) {
                for (to, talk) in self.crews[i].tick(now, &mut self.post.dice) {
                    self.post.send(house(i), to, talk);
                }
            }
            while let Some((from, to, talk)) = self.post.next(now + 100) {
                let i = number(to);
                if self.off[i] {
                    continue;
                }
                let (now, dice) = (self.post.now, &mut self.post.dice);
                for (to, talk) in self.crews[i].hear(from, talk, now, dice) {
                    self.post.send(house(i), to, talk);
                }
            }
        }
    }

    /// When did each member first note this state for `who`, after `from`?
    pub fn noted(&self, who: usize, state: State, from: u64) -> Vec<u64> {
        let first = |crew: &Crew| {
            let mut notes = crew.diary.iter().filter(|(time, news)| {
                *time >= from && news.who == house(who) && news.state == state
            });
            notes.next().map(|(time, _)| *time)
        };
        self.crews.iter().filter_map(first).collect()
    }
}
