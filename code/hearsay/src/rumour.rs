//! A rumour in a village, round by round.
use crate::dice::Dice;

pub struct Village {
    pub knows: Vec<bool>,
    /// For how many more rounds each member goes on telling.
    pub left: Vec<usize>,
    pub letters: usize,
    pub lose: usize,
    pub dice: Dice,
}

impl Village {
    pub fn new(members: usize, rounds: usize, lose: usize, seed: u64) -> Self {
        let mut village = Village {
            knows: vec![false; members],
            left: vec![0; members],
            letters: 0,
            lose,
            dice: Dice(seed),
        };
        village.knows[0] = true;
        village.left[0] = rounds;
        village
    }

    pub fn count(&self) -> usize {
        self.knows.iter().filter(|knows| **knows).count()
    }

    /// A letter to somebody picked by chance. `None`: it got lost.
    fn post(&mut self) -> Option<usize> {
        self.letters += 1;
        let to = self.dice.below(self.knows.len());
        (!self.dice.percent(self.lose)).then_some(to)
    }

    /// Everybody who is still telling tells `tell` others.
    pub fn tell(&mut self, tell: usize, rounds: usize) {
        let telling: Vec<usize> =
            (0..self.left.len()).filter(|i| self.left[*i] > 0).collect();
        for me in telling {
            self.left[me] -= 1;
            for _ in 0..tell {
                if let Some(to) = self.post()
                    && !self.knows[to]
                {
                    self.knows[to] = true;
                    self.left[to] = rounds;
                }
            }
        }
    }

    /// Everybody compares notes with one other. Then both know.
    pub fn compare(&mut self) {
        let before = self.knows.clone();
        for me in 0..before.len() {
            if let Some(other) = self.post()
                && (before[me] || before[other])
            {
                self.knows[me] = true;
                self.knows[other] = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn telling_for_ever_reaches_everybody() {
        let mut village = Village::new(1000, usize::MAX, 0, 1);
        for _ in 0..40 {
            village.tell(1, usize::MAX);
        }
        assert_eq!(village.count(), 1000);
    }

    #[test]
    fn comparing_reaches_everybody_though_half_is_lost() {
        let mut village = Village::new(1000, 0, 50, 1);
        for _ in 0..40 {
            village.compare();
        }
        assert_eq!(village.count(), 1000);
    }
}
