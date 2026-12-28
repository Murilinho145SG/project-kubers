//! Where the player has been, to go back there, and forward again.

/// How many screens are kept. Nobody goes back further than that.
const MOST: usize = 40;

/// Where the player wants to go.
pub(super) enum Go<S> {
    To(S),
    Back,
    Forward,
    /// Back from a screen that is done with, and cannot be gone forward to.
    Leave,
}

/// The screens before the one that is shown, and those after it.
pub(super) struct Trail<S> {
    behind: Vec<S>,
    ahead: Vec<S>,
    /// Asked for while a screen is shown, and done once it is not.
    next: Option<Go<S>>,
}

impl<S> Default for Trail<S> {
    fn default() -> Self {
        Self {
            behind: Vec::new(),
            ahead: Vec::new(),
            next: None,
        }
    }
}

impl<S: Default> Trail<S> {
    pub(super) fn go(&mut self, go: Go<S>) {
        self.next = Some(go);
    }

    /// Changes the screen if that was asked for, and is another one by
    /// `is_same`. Tells whether it did.
    pub(super) fn follow(&mut self, here: &mut S, is_same: impl Fn(&S, &S) -> bool) -> bool {
        let (next, left) = match self.next.take() {
            None => return false,
            Some(Go::To(screen)) if is_same(here, &screen) => return false,
            Some(Go::To(screen)) => {
                self.ahead.clear();
                (Some(screen), Some(&mut self.behind))
            }
            Some(Go::Back) => (self.behind.pop(), Some(&mut self.ahead)),
            Some(Go::Forward) => (self.ahead.pop(), Some(&mut self.behind)),
            // Something else has to be shown, even with nothing behind.
            Some(Go::Leave) => (Some(self.behind.pop().unwrap_or_default()), None),
        };
        let Some(next) = next else {
            return false;
        };
        let old = std::mem::replace(here, next);
        if let Some(left) = left {
            left.push(old);
        }
        if self.behind.len() > MOST {
            self.behind.remove(0);
        }
        true
    }

    pub(super) fn has_behind(&self) -> bool {
        !self.behind.is_empty()
    }

    pub(super) fn has_ahead(&self) -> bool {
        !self.ahead.is_empty()
    }

    /// The screens before this one, the last one first.
    pub(super) fn behind(&self) -> impl Iterator<Item = &S> {
        self.behind.iter().rev()
    }

    /// All screens but the one that is shown.
    pub(super) fn others(&mut self) -> impl Iterator<Item = &mut S> {
        self.behind.iter_mut().chain(&mut self.ahead)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn go(trail: &mut Trail<u8>, here: &mut u8, go: Go<u8>) -> u8 {
        trail.go(go);
        trail.follow(here, u8::eq);
        *here
    }

    #[test]
    fn players_go_back_and_forward_the_way_they_came() {
        let (mut trail, mut here) = (Trail::default(), 0);
        assert_eq!(go(&mut trail, &mut here, Go::Back), 0);
        go(&mut trail, &mut here, Go::To(1));
        go(&mut trail, &mut here, Go::To(2));
        go(&mut trail, &mut here, Go::To(2));
        assert_eq!(go(&mut trail, &mut here, Go::Back), 1);
        assert_eq!(go(&mut trail, &mut here, Go::Back), 0);
        assert_eq!(go(&mut trail, &mut here, Go::Forward), 1);
        // Another way leaves the old one.
        go(&mut trail, &mut here, Go::To(3));
        assert!(!trail.has_ahead());
        assert_eq!(go(&mut trail, &mut here, Go::Leave), 1);
        assert!(!trail.has_ahead());
        assert!(trail.behind().eq(&[0]));
    }
}
