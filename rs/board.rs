use crate::bitboard::Bitboard;
use crate::castle::CastleRights;
use crate::color::ByColor;
use crate::color::Color;
use crate::moves::Move;
use crate::moves::MoveSpecial;
use crate::moves::attacks;
use crate::piece::ByPiece;
use crate::piece::Piece;
use crate::sigil;
use crate::square::BySquare;
use crate::square::Square;

#[derive(Debug)]
pub struct Board {
    // TODO: should these fields be factored out into a "pieces" sub-struct, so
    // that can be directly passed into some movegen functions, instead of the
    // whole board, for clarity? Might also help some lifecycle issues.
    boards: ByColor<ByPiece<Bitboard>>,
    composite_boards: ByColor<Bitboard>,
    full_composite: Bitboard,

    to_move: Color,

    enpassant_index: Option<Square>,
    castle_rights: CastleRights,
    halfmove_count: u8,

    // TODO: having this in here is really obnoxious lifecycle-wise. Is it
    // actually that expensive, should it be computed on demand? Maybe cached
    // with OnceCell or similar?
    expensive: BoardExpensive,

    zobrist: u64,
    zobrist_sq: ByColor<ByPiece<BySquare<u64>>>,
    zobrist_castle: [u64; 16],
    zobrist_enpassant: [u64; 8],
    zobrist_black: u64,
}

#[derive(Debug, Clone)]
struct BoardExpensive {
    king_attackers: Bitboard,
    pinned: Bitboard,
}

pub struct UnmakeMove {
    m: Move,
    enpassant_index: Option<Square>,
    castle_rights: CastleRights,
    halfmove_count: u8,
    expensive: BoardExpensive,
}

impl Board {
    pub const STARTING_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    #[cfg(test)] // Only used in tests at the moment.
    pub fn new(rand: &mut dyn rand_core::Rng) -> Self {
        Self::new_with_fen(Self::STARTING_FEN, rand).unwrap()
    }

    pub fn new_with_fen(fen: &str, rand: &mut dyn rand_core::Rng) -> Result<Self, &'static str> {
        let mut boards: ByColor<ByPiece<Bitboard>> = ByColor::default();
        let mut composite_boards: ByColor<Bitboard> = ByColor::default();
        let mut full_composite = Bitboard::default();

        let mut fen_fields = fen.split_whitespace();
        for (inverse_row, row_str) in fen_fields
            .next()
            .ok_or("Missing placements")?
            .split('/')
            .enumerate()
        {
            if inverse_row > 7 {
                return Err("Too many ranks");
            }
            let row = 7u8 - u8::try_from(inverse_row).unwrap();
            let mut col = 0u8;

            for c in row_str.chars() {
                if col > 7 {
                    return Err("Too many files");
                }
                if let Some(n) = c.to_digit(10) {
                    match u8::try_from(n) {
                        Err(_) | Ok(0) | Ok(9) => return Err("Invalid empty files"),
                        Ok(n) => col += n,
                    }
                } else {
                    let (color, piece) = sigil::parse(c).ok_or("Invalid piece")?;

                    let mask = Square::new_from_row_col(row, col).mask();
                    debug_assert!((boards[color][piece] & mask).is_empty());
                    debug_assert!((composite_boards[color] & mask).is_empty());
                    debug_assert!((full_composite & mask).is_empty());
                    boards[color][piece] |= mask;
                    composite_boards[color] |= mask;
                    full_composite |= mask;
                    col += 1;
                }
            }
        }

        for (_, color_pieces) in boards.iter() {
            if color_pieces[Piece::King].0.count_ones() != 1 {
                return Err("Invalid kings");
            }
        }

        let to_move = match fen_fields
            .next()
            .ok_or("Missing active color")?
            .chars()
            .next()
        {
            Some('w') | Some('W') => Color::White,
            Some('b') | Some('B') => Color::Black,
            _ => return Err("Invalid active color"),
        };

        let mut castle_rights = CastleRights::empty();
        let castle_rights_str = fen_fields.next().ok_or("Missing castle rights")?;
        if !castle_rights_str.eq("-") {
            for castle_char in castle_rights_str.chars() {
                let new_right = match castle_char {
                    'K' => CastleRights::W_KS,
                    'k' => CastleRights::B_KS,
                    'Q' => CastleRights::W_QS,
                    'q' => CastleRights::B_QS,
                    _ => return Err("Unknown castle right"),
                };

                castle_rights.insert(new_right);
            }
        }

        let enpassant_index_str = fen_fields.next().ok_or("Missing enpassant target")?;
        let enpassant_index = if enpassant_index_str.eq("-") {
            None
        } else {
            // Adjust: FEN records the square in the middle that the pawn passed
            // over. We record the destination square of the pawn move.
            let passed_over = Square::new_from_str(enpassant_index_str)
                .ok_or("Invalid enpassant target string")?;
            match passed_over.row() {
                2 => Some(Square::new_from_row_col(3, passed_over.col())),
                5 => Some(Square::new_from_row_col(4, passed_over.col())),
                _ => return Err("Invalid enpassant target square"),
            }
        };

        let halfmove_count: u8 = fen_fields
            .next()
            .ok_or("Missing halfmove count")?
            .parse()
            .map_err(|_| "Invalid halfmove count")?;

        let zobrist = rand.next_u64();
        let zobrist_sq = ByColor::new(std::array::from_fn(|_| {
            ByPiece::new(std::array::from_fn(|_| {
                BySquare::new(std::array::from_fn(|_| rand.next_u64()))
            }))
        }));
        let zobrist_castle = std::array::from_fn(|_| rand.next_u64());
        let zobrist_enpassant = std::array::from_fn(|_| rand.next_u64());
        let zobrist_black = rand.next_u64();

        let mut board = Board {
            boards,
            composite_boards,
            full_composite,
            to_move,
            enpassant_index,
            castle_rights,
            halfmove_count,
            expensive: BoardExpensive {
                king_attackers: Bitboard(0),
                pinned: Bitboard(0),
            },
            zobrist,
            zobrist_sq,
            zobrist_castle,
            zobrist_enpassant,
            zobrist_black,
        };

        board.update_expensive();

        Ok(board)
    }

    pub fn fen(&self) -> String {
        let mut fen = String::new();

        for row in (0u8..8).rev() {
            let mut empty = 0u8;
            for col in 0u8..8 {
                let sq = Square::new_from_row_col(row, col);
                match self.at(sq) {
                    None => empty += 1,
                    Some((c, p)) => {
                        if empty > 0 {
                            fen.push(char::from(b'0' + empty));
                            empty = 0;
                        }
                        let c = sigil::unparse(c, p);
                        fen.push(c);
                    }
                }
            }

            if empty > 0 {
                fen.push(char::from(b'0' + empty));
            }

            if row > 0 {
                fen.push('/');
            }
        }

        fen.push(' ');
        fen.push(match self.to_move {
            Color::White => 'w',
            Color::Black => 'b',
        });
        fen.push(' ');

        if self.castle_rights.is_empty() {
            fen.push('-');
        } else {
            if self.castle_rights.contains(CastleRights::W_KS) {
                fen.push('K');
            }
            if self.castle_rights.contains(CastleRights::W_QS) {
                fen.push('Q');
            }
            if self.castle_rights.contains(CastleRights::B_KS) {
                fen.push('k');
            }
            if self.castle_rights.contains(CastleRights::B_QS) {
                fen.push('q');
            }
        }

        fen.push(' ');

        match self.enpassant_index {
            None => fen.push('-'),
            Some(ep_sq) => {
                let passed_over_sq = match ep_sq.row() {
                    3 => Square::new_from_row_col(2, ep_sq.col()),
                    4 => Square::new_from_row_col(4, ep_sq.col()),
                    _ => panic!("Invalid ep_sq"),
                };
                fen += &passed_over_sq.to_string();
            }
        }

        fen.push(' ');
        fen += &self.halfmove_count.to_string();
        fen.push(' ');

        // XXX we don't track the fullmove count, I don't think it matters for
        // anything we use these FENs for?
        fen.push('1');

        fen
    }

    pub fn at(&self, sq: Square) -> Option<(Color, Piece)> {
        let mask = sq.mask();
        if (self.full_composite & mask).is_empty() {
            return None;
        }

        for (color, color_pieces) in self.composite_boards.iter() {
            if (*color_pieces & mask).is_empty() {
                continue;
            }
            for (piece, pieces) in self.boards[color].iter() {
                if (*pieces & mask).is_nonempty() {
                    return Some((color, piece));
                }
            }
            panic!("Composite color board marks piece but not found individual board")
        }

        panic!("Full composite board marks piece but not found in color composites")
    }

    pub fn boards(&self) -> &ByColor<ByPiece<Bitboard>> {
        &self.boards
    }

    pub fn composite_boards(&self) -> &ByColor<Bitboard> {
        &self.composite_boards
    }

    pub fn full_composite(&self) -> Bitboard {
        self.full_composite
    }

    pub fn to_move(&self) -> Color {
        self.to_move
    }

    pub fn enpassant_index(&self) -> Option<Square> {
        self.enpassant_index
    }

    pub fn castle_rights(&self) -> CastleRights {
        self.castle_rights
    }

    pub fn king_attackers(&self) -> Bitboard {
        self.expensive.king_attackers
    }

    pub fn pinned(&self) -> Bitboard {
        self.expensive.pinned
    }

    pub fn is_in_check(&self) -> bool {
        self.expensive.king_attackers.is_nonempty()
    }

    pub fn is_in_single_check(&self) -> bool {
        self.expensive.king_attackers.exactly_one_bit()
    }

    pub fn is_in_double_check(&self) -> bool {
        self.is_in_check() && !self.is_in_single_check()
    }

    pub fn zobrist(&self) -> u64 {
        self.zobrist
    }

    pub fn make_move(&mut self, m: Move) -> UnmakeMove {
        let u = UnmakeMove {
            m,
            enpassant_index: self.enpassant_index,
            castle_rights: self.castle_rights,
            halfmove_count: self.halfmove_count,
            expensive: self.expensive.clone(),
        };

        let src = m.src();
        let dest = m.dest();
        let p = m.piece();
        let capture = m.capture();
        let c: Color = self.to_move;

        debug_assert_eq!(self.at(src), Some((c, p)));
        match capture {
            None => debug_assert_eq!(self.at(dest), None),
            Some(cp) => debug_assert_eq!(self.at(dest), Some((!c, cp))),
        }

        if p == Piece::Pawn || capture.is_some() {
            self.halfmove_count = 0;
        } else {
            self.halfmove_count += 1;
        }

        if !self.castle_rights.is_empty() {
            self.zobrist ^= self.zobrist_castle[usize::from(self.castle_rights.bits())];

            if src.idx() == 0 || dest.idx() == 0 {
                self.castle_rights.remove(CastleRights::W_QS);
            }
            if src.idx() == 7 || dest.idx() == 7 {
                self.castle_rights.remove(CastleRights::W_KS);
            }
            if src.idx() == 56 || dest.idx() == 56 {
                self.castle_rights.remove(CastleRights::B_QS);
            }
            if src.idx() == 63 || dest.idx() == 63 {
                self.castle_rights.remove(CastleRights::B_KS);
            }

            if p == Piece::King {
                self.castle_rights.remove(CastleRights::both_color(c));
            }

            self.zobrist ^= self.zobrist_castle[usize::from(self.castle_rights.bits())];
        }

        if let Some(ep_sq) = self.enpassant_index {
            self.zobrist ^= self.zobrist_enpassant[usize::from(ep_sq.col())];
        }
        if p == Piece::Pawn && (i16::from(src.idx()) - i16::from(dest.idx())).abs() == 16 {
            self.enpassant_index = Some(dest);
            self.zobrist ^= self.zobrist_enpassant[usize::from(dest.col())];
        } else {
            self.enpassant_index = None;
        }

        self.make_unmake_common(m);
        self.to_move = !self.to_move;

        self.update_expensive();

        debug_assert_eq!(self.boards[Color::White][Piece::King].0.count_ones(), 1);
        debug_assert_eq!(self.boards[Color::Black][Piece::King].0.count_ones(), 1);

        debug_assert_eq!(
            self.full_composite,
            self.composite_boards[Color::White] | self.composite_boards[Color::Black]
        );

        debug_assert!(
            (self.composite_boards[Color::White] & self.composite_boards[Color::Black]).is_empty(),
        );

        u
    }

    pub fn unmake_move(&mut self, u: UnmakeMove) -> () {
        self.to_move = !self.to_move;
        self.make_unmake_common(u.m);

        if let Some(ep_sq) = self.enpassant_index {
            self.zobrist ^= self.zobrist_enpassant[usize::from(ep_sq.col())];
        }
        self.enpassant_index = u.enpassant_index;
        if let Some(ep_sq) = self.enpassant_index {
            self.zobrist ^= self.zobrist_enpassant[usize::from(ep_sq.col())];
        }

        self.zobrist ^= self.zobrist_castle[usize::from(self.castle_rights.bits())];
        self.castle_rights = u.castle_rights;
        self.zobrist ^= self.zobrist_castle[usize::from(self.castle_rights.bits())];

        self.halfmove_count = u.halfmove_count;
        self.expensive = u.expensive;
    }

    // TODO: should this take a const template parameter to skip computing
    // zobrist, which we can put into the UnmakeMove? And we can use to compute
    // the NNUE value when we have that?
    fn make_unmake_common(&mut self, m: Move) -> () {
        let src = m.src();
        let dest = m.dest();
        let p = m.piece();
        let capture = m.capture();
        let promo = m.promo();
        let c = self.to_move;

        self.toggle(c, p, src);
        self.toggle(c, promo.unwrap_or(p), dest);

        if let Some(cap_p) = capture {
            self.toggle(!c, cap_p, dest);
        }

        match m.special() {
            None => (),
            Some(MoveSpecial::Castle) => {
                let (rook_src, rook_dest) = match dest.col() {
                    2 => (
                        Square::new_from_idx(dest.idx() - 2),
                        Square::new_from_idx(dest.idx() + 1),
                    ),
                    6 => (
                        Square::new_from_idx(dest.idx() + 1),
                        Square::new_from_idx(dest.idx() - 1),
                    ),
                    _ => panic!("Invalid castle"),
                };
                self.toggle(c, Piece::Rook, rook_src);
                self.toggle(c, Piece::Rook, rook_dest);
            }
            Some(MoveSpecial::EnPassant) => {
                let captured_pawn_sq = match c {
                    Color::White => Square::new_from_idx(dest.idx() - 8),
                    Color::Black => Square::new_from_idx(dest.idx() + 8),
                };
                self.toggle(!c, Piece::Pawn, captured_pawn_sq);
            }
        }

        self.zobrist ^= self.zobrist_black;
    }

    fn toggle(&mut self, color: Color, piece: Piece, sq: Square) {
        let mask = sq.mask();
        self.boards[color][piece] ^= mask;
        self.composite_boards[color] ^= mask;
        self.full_composite ^= mask;

        self.zobrist ^= self.zobrist_sq[color][piece][sq];
    }

    fn update_expensive(&mut self) {
        self.expensive.king_attackers = attacks::attackers(
            &self,
            !self.to_move,
            self.boards[self.to_move][Piece::King].only_sq(),
            self.full_composite,
        );
        self.expensive.pinned = attacks::pinned(&self, self.to_move);
    }
}

impl std::fmt::Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        const SEPARATOR: &str = "+---+---+---+---+---+---+---+---+";
        write!(f, "{}\n", SEPARATOR)?;

        for row in (0u8..8u8).rev() {
            write!(f, "|")?;
            for col in 0u8..8u8 {
                let sigil = match self.at(Square::new_from_row_col(row, col)) {
                    None => ' ',
                    Some((c, p)) => sigil::unparse(c, p),
                };
                write!(f, " {} |", sigil)?;
            }
            write!(f, "\n{}\n", SEPARATOR)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::rng;

    use super::*;

    #[test]
    fn move_from_starting() {
        let mut b = Board::new(&mut rng::deterministic());

        assert_eq!(b.boards[Color::White][Piece::Pawn].0, 0xff00);
        assert_eq!(b.boards[Color::Black][Piece::Pawn].0, 0xff000000000000);
        assert_eq!(b.enpassant_index, None);
        assert_eq!(b.halfmove_count, 0);
        assert_eq!(b.expensive.king_attackers.0, 0);
        assert_eq!(b.expensive.pinned.0, 0);
        assert_eq!(b.to_move, Color::White);

        let z = b.zobrist;
        let src = Square::new_from_row_col(1, 0);
        let dest = Square::new_from_row_col(3, 0);
        let m = Move::new(src, dest, Piece::Pawn, None, None, None);
        let u = b.make_move(m);

        assert_eq!(b.boards[Color::White][Piece::Pawn].0, 0x100fe00);
        assert_eq!(b.boards[Color::Black][Piece::Pawn].0, 0xff000000000000);
        assert_eq!(b.enpassant_index, Some(dest));
        assert_eq!(b.halfmove_count, 0);
        assert_eq!(b.expensive.king_attackers.0, 0);
        assert_eq!(b.expensive.pinned.0, 0);
        assert_eq!(b.to_move, Color::Black);
        assert_ne!(b.zobrist, z);

        b.unmake_move(u);

        assert_eq!(b.boards[Color::White][Piece::Pawn].0, 0xff00);
        assert_eq!(b.boards[Color::Black][Piece::Pawn].0, 0xff000000000000);
        assert_eq!(b.enpassant_index, None);
        assert_eq!(b.halfmove_count, 0);
        assert_eq!(b.expensive.king_attackers.0, 0);
        assert_eq!(b.expensive.pinned.0, 0);
        assert_eq!(b.to_move, Color::White);
        assert_eq!(b.zobrist, z);
    }

    #[test]
    fn king_attackers() {
        let b = Board::new_with_fen(
            "8/8/2k5/8/B1Q1K3/8/2R4R/8 b - - 0 1",
            &mut rng::deterministic(),
        )
        .unwrap();
        assert_eq!(b.expensive.king_attackers.0, 0x5000000);
    }

    #[test]
    fn pinned() {
        let b = Board::new_with_fen(
            "6r1/1k6/2b5/8/4P3/5NP1/q4PK1/8 w - - 0 1",
            &mut rng::deterministic(),
        )
        .unwrap();
        assert_eq!(b.expensive.pinned.0, 0x402000);
    }

    #[test]
    fn fen() {
        let b1 = Board::new(&mut rng::deterministic());
        assert_eq!(b1.fen(), Board::STARTING_FEN);

        let f2 = "8/8/1k6/2b5/2pP4/8/5K2/8 b - d3 0 1";
        let b2 = Board::new_with_fen(f2, &mut rng::deterministic()).unwrap();
        assert_eq!(b2.fen(), f2);
    }
}
