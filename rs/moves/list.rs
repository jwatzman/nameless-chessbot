use crate::moves::Move;

const MAX_MOVES: usize = 256usize;

pub struct Movelist {
    moves: [Move; MAX_MOVES],
    n: usize,
}

impl Movelist {
    pub fn new() -> Self {
        Movelist {
            // TODO: this preemptively zeroes the array -- do we want
            // MaybeUninit or even arrayvec or tinyvec here instead? (Probably
            // don't want to pay the cost of zeroing and/or heap allocation on
            // every move? Should think and benchmark.)
            moves: [Move::NULL; MAX_MOVES],
            n: 0,
        }
    }

    pub fn push(&mut self, m: Move) {
        self.moves[self.n] = m;
        self.n += 1;
    }

    pub fn into_simple_iter(self) -> MovelistSimpleIter {
        MovelistSimpleIter { l: self }
    }
}

#[repr(transparent)]
pub struct MovelistSimpleIter {
    l: Movelist,
}

impl Iterator for MovelistSimpleIter {
    type Item = Move;

    fn next(&mut self) -> Option<Self::Item> {
        if self.l.n == 0 {
            None
        } else {
            self.l.n -= 1;
            let m = self.l.moves[self.l.n];
            debug_assert!(!m.is_null());
            Some(m)
        }
    }
}
