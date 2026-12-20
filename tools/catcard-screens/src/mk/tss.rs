use super::{Scene, frame};
use catcard_ui::approval::TssPrompt;

pub(super) const SCENES: &[Scene] = &[
    ("tss-delete", "Delete a required share", |_| {
        frame(|c| delete_share(3).draw(c).unwrap())
    }),
    (
        "tss-delete-spare",
        "Delete one of three shares with two needed",
        |_| frame(|c| delete_share(2).draw(c).unwrap()),
    ),
    ("tss-restore", "Restore the full key", |_| {
        frame(|c| TssPrompt::Restore { needed: 2 }.draw(c).unwrap())
    }),
];

fn delete_share(needed: u8) -> TssPrompt {
    TssPrompt::Delete {
        fingerprint: [0x0F, 0x05, 0x6E, 0x8C],
        member: 1,
        members: 3,
        needed,
    }
}
