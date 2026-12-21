use rand::{Rng, seq::SliceRandom};
use siren_common::data_structure::Cid;

#[derive(Debug, Default)]
pub struct ShuffleState {
    order: Vec<Cid>,
    index: usize,
}

impl ShuffleState {
    pub fn anchored(cids: &[Cid], current: &str, rng: &mut impl Rng) -> Self {
        let mut rest: Vec<_> = cids
            .iter()
            .filter(|c| c.as_str() != current)
            .cloned()
            .collect();
        rest.shuffle(rng);
        let mut order = vec![current.to_owned()];
        order.extend(rest);
        Self { order, index: 0 }
    }
    pub fn advance(&mut self, cids: &[Cid], current: &str, rng: &mut impl Rng) -> Option<Cid> {
        if cids.is_empty() {
            return None;
        }
        self.index += 1;
        if self.index >= self.order.len() {
            self.order = cids.to_vec();
            self.order.shuffle(rng);
            if self.order.len() > 1 && self.order.first().is_some_and(|c| c == current) {
                let replacement = rng.random_range(1..self.order.len());
                self.order.swap(0, replacement);
            }
            self.index = 0;
        }
        self.order.get(self.index).cloned()
    }
}
