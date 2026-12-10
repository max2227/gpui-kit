//! Tests for the file components: public builders, pure formatting helpers and
//! one render smoke test.

use gpui::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    TestAppContext, Window, div,
};
use jiff::{Timestamp, ToSpan, civil::date};

use crate::input::InputState;

use super::{
    ArchiveEntry, ArchiveViewer, DownloadManager, DuplicateFinder, Duplicates, FileExplorer,
    FileGrid, FileItem, FileOperation, FileOperationProgress, FilePreview, FileSearch, FileView,
    FoundFile, RecentFile, RecentFiles, Transfer, TransferQueue, TransferState, archive::saving,
    duplicates::freed, item::detail, operation::headline, preview::kind, recent::day_label,
    transfer::status, transfers::tally,
};

fn then() -> Timestamp {
    Timestamp::from_second(1_700_000_000).expect("a time")
}

#[test]
fn test_record_builders() {
    let entry = ArchiveEntry::new("css/main.css", 12_000, 3_100);
    assert_eq!(entry.path, "css/main.css");
    assert_eq!((entry.size, entry.packed), (12_000, 3_100));

    let copies = Duplicates::new("a.jpg", 100, ["x/a.jpg", "y/a.jpg"]);
    assert_eq!(copies.name, "a.jpg");
    assert_eq!(copies.paths, ["x/a.jpg", "y/a.jpg"]);

    let recent = RecentFile::new("notes.md", "Home", then());
    assert_eq!(
        (recent.name.as_ref(), recent.folder.as_ref()),
        ("notes.md", "Home")
    );
    assert_eq!(recent.opened, then());

    let found = FoundFile::new("notes.md", "Home");
    assert_eq!(
        (found.name.as_ref(), found.folder.as_ref()),
        ("notes.md", "Home")
    );

    let transfer = Transfer::new(
        "t1",
        "video.mp4",
        true,
        0,
        80_000_000,
        TransferState::Queued,
    );
    assert_eq!(transfer.key, "t1");
    assert_eq!(transfer.name, "video.mp4");
    assert!(transfer.upload);
    assert_eq!((transfer.moved, transfer.total), (0, 80_000_000));
    assert_eq!(transfer.state, TransferState::Queued);
}

#[test]
fn test_view_builders() {
    let at = then();
    let entries = [
        super::DirEntry::file("notes.md", 1_200, at),
        super::DirEntry::folder("Photos", at),
    ];

    let _ = FileGrid::new("grid", entries.iter().cloned())
        .selected("notes.md")
        .on_select(|_, _, _| {})
        .on_open(|_, _, _| {});
    let _ = FileItem::new("row", entries[0].clone());
    let _ = FilePreview::new("peek", entries[0].clone()).text("# Notes");
    let _ = FileExplorer::new("explorer", ["Home"], [entries.to_vec()], FileView::List)
        .selected("notes.md")
        .on_view(|_, _, _| {})
        .on_navigate(|_, _, _| {})
        .on_select(|_, _, _| {})
        .on_open(|_, _, _| {});
    let _ = ArchiveViewer::new("zip", "site.zip", [ArchiveEntry::new("a.md", 10, 4)])
        .on_open(|_, _, _| {});
    let _ = DuplicateFinder::new("copies", [Duplicates::new("a.jpg", 100, ["x", "y"])])
        .marked(["y"])
        .on_mark(|_, _, _, _| {})
        .on_remove(|_, _, _| {});
    let _ =
        RecentFiles::new("recent", [RecentFile::new("notes.md", "Home", at)]).on_open(|_, _, _| {});
    let _ = TransferQueue::new(
        "queue",
        [Transfer::new(
            "t1",
            "a.mov",
            false,
            1,
            16,
            TransferState::Queued,
        )],
    )
    .cancel(|_, _, _| {});
    let _ = DownloadManager::new(
        "downloads",
        [Transfer::new(
            "d1",
            "setup.dmg",
            false,
            80,
            80,
            TransferState::Done,
        )],
    )
    .open(|_, _, _| {})
    .on_clear(|_, _| {});
    let _ = FileOperationProgress::new(
        "copy",
        FileOperation::Copy,
        12,
        "Backup",
        (4_000_000, 9_000_000),
        TransferState::Moving { rate: 800_000 },
    )
    .current("IMG_7.jpg")
    .on_cancel(|_, _| {});
}

#[test]
fn pure_file_helpers() {
    assert_eq!(
        detail(
            &super::DirEntry::file("a.txt", 2_400, then()),
            then() + 2.hours()
        ),
        "2.4 KB · 2 hours ago"
    );
    assert_eq!(
        detail(&super::DirEntry::folder("Docs", then()), then() + 2.hours()),
        "Folder · 2 hours ago"
    );
    assert_eq!(saving(1000, 250), 75);
    assert_eq!(saving(0, 0), 0);
    assert_eq!(saving(10, 20), 0);
    let copies = [Duplicates::new("a.jpg", 100, ["x", "y", "z"])];
    assert_eq!(freed(&copies, &["x".into(), "z".into()]), 200);
    assert_eq!(kind(&super::DirEntry::file("Brief.md", 1, then())), "MD");
    assert_eq!(kind(&super::DirEntry::file("Makefile", 1, then())), "File");
    assert_eq!(kind(&super::DirEntry::folder("Design", then())), "Folder");
    assert_eq!(day_label(date(2026, 9, 22), date(2026, 9, 22)), "Today");
    assert_eq!(day_label(date(2026, 9, 21), date(2026, 9, 22)), "Yesterday");
    assert_eq!(
        day_label(date(2026, 9, 20), date(2026, 9, 22)),
        "Sunday, September 20"
    );
    let moving = Transfer::new(
        "a",
        "a.mov",
        false,
        4_000_000,
        16_000_000,
        TransferState::Moving { rate: 2_000_000 },
    );
    assert_eq!(status(&moving), "4.0 MB of 16 MB · 2.0 MB/s · 6s left");
    assert_eq!(
        status(&Transfer::new(
            "a",
            "a.mov",
            false,
            4,
            16,
            TransferState::Paused
        )),
        "Paused at 4 B of 16 B"
    );
    let all = [
        Transfer::new("a", "a.mov", false, 0, 1, TransferState::Moving { rate: 1 }),
        Transfer::new("b", "b.mov", false, 0, 1, TransferState::Queued),
        Transfer::new("c", "c.mov", false, 0, 1, TransferState::Paused),
        Transfer::new("d", "d.mov", false, 0, 1, TransferState::Done),
    ];
    assert_eq!(tally(&all), "1 moving · 2 waiting");
    assert_eq!(
        headline(
            FileOperation::Copy,
            12,
            "Atrium",
            &TransferState::Moving { rate: 1 }
        ),
        "Copying 12 items to Atrium"
    );
    assert_eq!(
        headline(FileOperation::Move, 1, "Atrium", &TransferState::Done),
        "Moved 1 item to Atrium"
    );
}

struct Smoke {
    query: Entity<InputState>,
}

impl Render for Smoke {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let at = then();
        let entry = super::DirEntry::file("notes.md", 1_200, at);
        div()
            .w(gpui::px(640.0))
            .child(
                FileExplorer::new("explorer", ["Home"], [vec![entry.clone()]], FileView::Icons)
                    .on_open(|_, _, _| {}),
            )
            .child(FileGrid::new("grid", [entry.clone()]))
            .child(FileItem::new("item", entry.clone()))
            .child(FilePreview::new("peek", entry).text("# Notes"))
            .child(FileSearch::new(
                "search",
                &self.query,
                [FoundFile::new("notes.md", "Home")],
            ))
            .child(ArchiveViewer::new(
                "zip",
                "site.zip",
                [ArchiveEntry::new("a.md", 10, 4)],
            ))
            .child(RecentFiles::new(
                "recent",
                [RecentFile::new("notes.md", "Home", at)],
            ))
            .child(DuplicateFinder::new(
                "dupes",
                [Duplicates::new("a.jpg", 100, ["x", "y"])],
            ))
            .child(TransferQueue::new(
                "queue",
                [Transfer::new(
                    "t1",
                    "a.mov",
                    false,
                    1,
                    16,
                    TransferState::Queued,
                )],
            ))
            .child(DownloadManager::new(
                "downloads",
                [Transfer::new(
                    "d1",
                    "d.dmg",
                    false,
                    16,
                    16,
                    TransferState::Done,
                )],
            ))
            .child(FileOperationProgress::new(
                "copy",
                FileOperation::Copy,
                2,
                "Backup",
                (1, 2),
                TransferState::Moving { rate: 1 },
            ))
    }
}

#[gpui::test]
fn every_file_view_draws(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let (_, window) = cx.add_window_view(|window, cx| Smoke {
        query: cx.new(|cx| InputState::new(window, cx)),
    });
    window.update(|window, cx| window.draw(cx).clear(cx));
}
