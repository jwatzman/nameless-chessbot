use crate::{
    bitboard::Bitboard,
    square::{BySquare, Square},
};

const fn cast(src: Square, dest: Square) -> Bitboard {
    if src.idx() == dest.idx() {
        // Semantically, this maybe should return src.mask(), but this is what
        // the original C code did, and I don't think the movegen code will ever
        // actually use this case anyway.
        return Bitboard(0);
    }

    let src_row = src.row();
    let src_col = src.col();
    let dest_row = dest.row();
    let dest_col = dest.col();

    let row_delta = (dest_row as i8) - (src_row as i8);
    let col_delta = (dest_col as i8) - (src_col as i8);

    if src_row != dest_row && src_col != dest_col && row_delta.abs() != col_delta.abs() {
        return Bitboard(0);
    }

    let mut sq = src;
    let mut result = sq.mask();
    while let Some(next) = sq.with_row_col_offset(row_delta.signum(), col_delta.signum()) {
        sq = next;
        result.0 |= sq.mask().0;
    }

    result
}

pub const fn raycasts() -> BySquare<BySquare<Bitboard>> {
    let mut arr = [const { BySquare::new([Bitboard(0); 64]) }; 64];

    let mut src_idx = 0u8;
    while src_idx < 64 {
        let mut inner_arr = [Bitboard(0); 64];
        let src = Square::new_from_idx(src_idx);

        let mut dest_idx = 0u8;
        while dest_idx < 64 {
            let dest = Square::new_from_idx(dest_idx);
            inner_arr[dest_idx as usize] = cast(src, dest);

            dest_idx += 1;
        }

        arr[src_idx as usize] = BySquare::new(inner_arr);
        src_idx += 1;
    }

    BySquare::new(arr)
}
