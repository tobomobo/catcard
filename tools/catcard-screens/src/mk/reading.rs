use super::{Board, Fb, Scene, frame};
use catcard_ui::{
    mk::FONTS,
    scroll::{self, Line, ScrollView},
};

pub(super) const SCENES: &[Scene] = &[
    ("identity", "Device identity", |b| identity(b, false)),
    ("identity-end", "Device identity, last rows", |b| {
        identity(b, true)
    }),
];

fn identity(board: Board, end: bool) -> Fb {
    let hardware = match board {
        Board::Mk3 => "hardware: mk3 (STM32L496)",
        Board::Mk4 => "hardware: mk4 (STM32L4S5)",
        Board::Mk5 => "hardware: mk5 (STM32L4S5)",
        Board::Q1 => unreachable!(),
    };
    let rows = [
        Line::title("Identity"),
        Line::reading("CatCard 7.0.0 (2026-12-21 09:00)"),
        Line::reading(hardware),
        Line::reading("bootloader: sample 1.0"),
        Line::reading("bag: unbagged"),
        Line::reading("fingerprint: 9807A7B0"),
        Line::reading("oldest firmware allowed: 2026-09-10 08:00"),
        Line::reading("STM32 UID: previous page"),
    ];
    let mut view = ScrollView::build(&rows, 128, 64, FONTS);
    assert!(view.whole());
    if end {
        view.set_off(view.max_off());
    }
    frame(|c| scroll::render(c, &view))
}
