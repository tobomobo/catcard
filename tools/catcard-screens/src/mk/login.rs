use super::{Fb, Scene, frame};
use catcard_ui::{pinpage::mk, scramble::Layout};

pub(super) const SCENES: &[Scene] = &[
    ("pin-prefix", "PIN entry", |_| {
        pin("PIN prefix", 4, None, None)
    }),
    ("pin-empty", "Empty PIN", |_| {
        pin("PIN prefix", 0, None, None)
    }),
    ("pin-scramble", "Scrambled keys", |_| {
        pin("PIN prefix", 4, None, Some(keys()))
    }),
    ("pin-scramble-empty", "Scrambled keys before typing", |_| {
        pin("PIN prefix", 0, None, Some(keys()))
    }),
    ("pin-test", "Test scrambled keys", |_| {
        pin("Test: suffix", 2, None, Some(keys()))
    }),
    ("pin-identity", "Keys as printed", |_| {
        pin("PIN prefix", 2, None, Some(Layout::PLAIN))
    }),
    ("pin-last", "Last try", |_| {
        pin("PIN suffix", 4, Some(1), Some(keys()))
    }),
    ("pin-words", "Anti-phishing words", |_| {
        frame(|c| mk::words(c, ["orbit", "lantern"], false))
    }),
    ("pin-new", "Learn new words", |_| {
        frame(|c| mk::words(c, ["orbit", "lantern"], true))
    }),
    ("pin-wrong", "Wrong PIN", |_| frame(|c| mk::wrong(c, 1, 9))),
];

fn keys() -> Layout {
    let mut draws = [5, 0, 6, 2, 4, 1, 3, 0, 1].into_iter();
    Layout::shuffled(|_| Ok::<_, ()>(draws.next().unwrap())).unwrap()
}

fn pin(heading: &str, typed: usize, left: Option<u32>, layout: Option<Layout>) -> Fb {
    frame(|c| mk::pin(c, heading, typed, 2..=6, left, layout.as_ref()))
}
