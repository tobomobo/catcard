use super::{Board, Fb, Scene, frame};
use catcard_ui::{
    approval::mk_rng_approval,
    mk::FONTS,
    pager::Scramble,
    scroll::{self, Line, ScrollView},
};

pub(super) const SCENES: &[Scene] = &[
    ("seed-words", "First backup words", |b| backup(b, false)),
    ("seed-end", "Last backup words", |b| backup(b, true)),
    ("rng-approval", "RNG sharing", |_| frame(mk_rng_approval)),
];

fn backup(board: Board, end: bool) -> Fb {
    let words = [
        "orbit", "lantern", "cactus", "velvet", "harbor", "glimpse", "tunnel", "pepper", "anchor",
        "meadow", "fossil", "ripple",
    ];
    let texts: Vec<_> = words
        .iter()
        .enumerate()
        .map(|(i, w)| format!("{:2}  {w}", i + 1))
        .collect();
    let mut lines = vec![if board == Board::Mk3 {
        Line::title("Write 12 words")
    } else {
        Line::body("Write 12 words").small().aside("1: BitCan")
    }];
    lines.extend(texts.iter().map(|s| Line::body(s).secret()));
    let mut view =
        ScrollView::build(&lines, 128, 64, FONTS).with_scramble(Scramble::new(0x5eed_1234));
    if end {
        view.set_off(view.max_off());
    }
    frame(|c| scroll::render(c, &view))
}
