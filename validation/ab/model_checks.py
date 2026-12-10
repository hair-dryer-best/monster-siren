#!/usr/bin/env python3
"""Independent behavioral model checks, NOT compilation or execution of Rust.

Run with Python 3: python validation/ab/model_checks.py
The model mirrors src/viewport.rs and exercises the intended navigation rules.
Cargo/Ratatui regression tests are the authoritative implementation checks.
"""
from dataclasses import dataclass
import hashlib
from pathlib import Path
import random
import re


@dataclass
class Viewport:
    offset: int = 0
    rows: int = 0

    def visible_offset(self, selected: int, length: int, rows: int) -> int:
        if rows == 0 or length == 0:
            return 0
        selected = min(selected, length - 1)
        maximum = max(0, length - rows)
        offset = min(self.offset, maximum)
        if selected < offset:
            offset = selected
        elif selected - offset >= rows:
            offset = max(0, selected - (rows - 1))
        return min(offset, maximum)

    def reveal(self, selected: int, length: int) -> None:
        self.offset = self.visible_offset(selected, length, self.rows)

    def resize(self, rows: int, selected: int, length: int) -> None:
        self.rows = rows
        self.reveal(selected, length)

    def follow(self, previous: int, selected: int, length: int) -> None:
        if self.rows == 0 or length == 0:
            self.offset = 0
            return
        margin = min(self.rows // 3, (self.rows - 1) // 2)
        upper, lower = margin, self.rows - 1 - margin
        if selected > previous:
            self.offset = max(self.offset, max(0, selected - lower))
        elif selected < previous:
            self.offset = min(self.offset, max(0, selected - upper))
        self.reveal(selected, length)

    def restore_row(self, selected: int, row: int, length: int) -> None:
        row = min(row, max(0, self.rows - 1))
        self.offset = max(0, selected - row)
        self.reveal(selected, length)


def invariant(view: Viewport, selected: int, length: int) -> None:
    if not length or not view.rows:
        assert view.offset == 0
        return
    assert 0 <= view.offset <= max(0, length - view.rows)
    assert view.offset <= selected < min(length, view.offset + view.rows)


def main() -> None:
    movement_checks = 0
    for length in range(129):
        for rows in range(41):
            view = Viewport()
            view.resize(rows, 0, length)
            last = max(0, length - 1)
            for previous, selected in (
                [(i - 1, i) for i in range(1, last + 1)]
                + [(i + 1, i) for i in range(last - 1, -1, -1)]
            ):
                before = view.offset
                view.follow(previous, selected, length)
                invariant(view, selected, length)
                assert (view.offset >= before) if selected > previous else (view.offset <= before)
                if length <= rows:
                    assert view.offset == 0
                movement_checks += 1

    # A closed-form oracle for long-list forward/backward movement.
    for length, rows in [(100, 12), (10_000, 12), (10_000, 55), (13, 12)]:
        margin = min(rows // 3, (rows - 1) // 2)
        lower = rows - 1 - margin
        view = Viewport(0, rows)
        for selected in range(1, length):
            view.follow(selected - 1, selected, length)
            assert view.offset == min(max(0, selected - lower), max(0, length - rows))
            movement_checks += 1
        for selected in range(length - 2, -1, -1):
            view.follow(selected + 1, selected, length)
            assert view.offset == min(max(0, selected - margin), max(0, length - rows))
            movement_checks += 1

    # Every valid saved parent viewport must survive an unchanged round trip.
    return_checks = 0
    for length in range(1, 81):
        for rows in range(1, 25):
            for offset in range(max(0, length - rows) + 1):
                for selected in range(offset, min(length, offset + rows)):
                    view = Viewport(9999, rows)  # unrelated child-list offset
                    view.restore_row(selected, selected - offset, length)
                    assert view.offset == offset
                    return_checks += 1

    rng = random.Random(20260914)
    random_checks = 100_000
    for _ in range(random_checks):
        length, rows = rng.randrange(500), rng.randrange(65)
        selected = rng.randrange(max(1, length))
        offset = rng.randrange(2000)
        view = Viewport(offset, rows)
        view.reveal(selected, length)
        invariant(view, selected, length)
        if length and rows:
            low = max(0, selected - rows + 1)
            high = min(selected, max(0, length - rows))
            assert view.offset == min(max(offset, low), high)
        view.restore_row(selected, rng.randrange(100), length)
        invariant(view, selected, length)

    # Identity takes precedence over a saved index after a refresh/rename.
    parent = [f"album-{i:03}" for i in range(100)]
    saved_cid, saved_index, saved_row = parent[40], 40, 7
    reordered = parent[:]
    reordered.remove(saved_cid)
    reordered.insert(60, saved_cid)
    selected = reordered.index(saved_cid)
    view = Viewport(0, 12)
    view.restore_row(selected, saved_row, len(reordered))
    assert (selected, view.offset) == (60, 53)
    missing = [cid for cid in parent if cid != saved_cid]
    selected = min(saved_index, len(missing) - 1)
    view.restore_row(selected, saved_row, len(missing))
    assert (missing[selected], view.offset) == ("album-041", 33)
    for rows in [1, 4, 6, 12, 40]:
        view.resize(rows, 0, 0)
        view.restore_row(40, saved_row, 100)
        invariant(view, 40, 100)
        assert 40 - view.offset == min(saved_row, rows - 1)

    # Geometry: title + padding + exactly 3 lyrics + padding + progress + borders.
    geometry_checks = 0
    for padding, content, total in [(0, 5, 7), (1, 7, 9)]:
        occupied = [0, 1 + padding, 2 + padding, 3 + padding, content - 1]
        assert len(set(occupied)) == 5
        assert total == content + 2
        assert set(range(content)) - set(occupied) == (set() if padding == 0 else {1, 5})
        for height in range(16, 257):
            browser_rows = height - total - 3
            assert browser_rows > 0
            assert 1 + padding + 3 + padding == content - 1
            geometry_checks += 1

    print("Independent Python model checks: PASS")
    print(f"Sequential movement transitions checked: {movement_checks:,}")
    print(f"Exact unchanged album-parent restorations checked: {return_checks:,}")
    print(f"Random clamp/resize/restore cases checked: {random_checks:,}")
    print(f"A/B terminal-height geometry cases checked: {geometry_checks:,}")
    print("Additional checks: renamed/missing album identity, clamped saved visual row, 10k items")
    print("IMPORTANT: These checks did NOT compile or execute the Rust/Ratatui implementation.")
    root = Path(__file__).resolve().parents[2]
    source = root / "src/viewport.rs"
    if source.exists():
        print("Rust viewport source SHA-256:", hashlib.sha256(source.read_bytes()).hexdigest())
        tests = [root / "src/viewport.rs", root / "tests/browser_navigation.rs", root / "tests/player_layout.rs"]
        print("Added Rust #[test] cases (not run here):", sum(len(re.findall(r"#\[test\]", f.read_text())) for f in tests))


if __name__ == "__main__":
    main()
