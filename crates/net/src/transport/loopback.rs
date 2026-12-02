//! In-process transport for single-player and tests.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use super::{PeerId, Transport};

type Inboxes = Rc<RefCell<Vec<VecDeque<(PeerId, Vec<u8>)>>>>;

pub struct Loopback {
    me: PeerId,
    inboxes: Inboxes,
    /// Drop every `drop_every`th send (0 = never), to exercise resends.
    drop_every: u32,
    sent: u32,
}

impl Loopback {
    /// `n` connected endpoints; endpoint `i` is peer `i`, and endpoint 0 is the host.
    pub fn hub(n: usize) -> Vec<Self> {
        let inboxes: Inboxes = Rc::new(RefCell::new(vec![VecDeque::new(); n]));
        (0..n)
            .map(|i| Self {
                me: i as PeerId,
                inboxes: inboxes.clone(),
                drop_every: 0,
                sent: 0,
            })
            .collect()
    }

    /// Drops every `n`th packet this endpoint sends.
    #[must_use]
    pub fn lossy(mut self, n: u32) -> Self {
        self.drop_every = n;
        self
    }
}

impl Transport for Loopback {
    fn send(&mut self, to: PeerId, bytes: &[u8]) {
        self.sent += 1;
        if self.drop_every > 0 && self.sent.is_multiple_of(self.drop_every) {
            return;
        }
        if let Some(inbox) = self.inboxes.borrow_mut().get_mut(usize::from(to)) {
            inbox.push_back((self.me, bytes.to_vec()));
        }
    }

    fn recv(&mut self) -> Option<(PeerId, Vec<u8>)> {
        self.inboxes.borrow_mut()[usize::from(self.me)].pop_front()
    }
}

#[cfg(test)]
#[path = "../../../../tests/crates/net/src/transport/loopback.rs"]
mod tests;
