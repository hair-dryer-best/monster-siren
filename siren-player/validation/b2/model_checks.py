#!/usr/bin/env python3
"""Independent Python specification models, NOT execution of the Rust code.

Run: python validation/b2/model_checks.py
Requires Python packages regex and wcwidth for the Unicode model.
The Rust tests and TestBackend renderings remain the implementation checks.
"""
from dataclasses import dataclass
import importlib.util
from pathlib import Path
import random
import re
import sys

import regex
from wcwidth import wcswidth

ROOT = Path(__file__).resolve().parents[2]
# Reuse the unchanged, independently implemented viewport specification model.
spec = importlib.util.spec_from_file_location('b2_viewport_model', ROOT / 'validation/ab/model_checks.py')
assert spec is not None and spec.loader is not None
viewport_module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = viewport_module
spec.loader.exec_module(viewport_module)
Viewport = viewport_module.Viewport
invariant = viewport_module.invariant
config = (ROOT / 'src/config.rs').read_text(encoding='utf-8')
INITIAL = int(re.search(r'initial_delay: Duration::from_millis\((\d+)\)', config)[1])
STEP = int(re.search(r'step_interval: Duration::from_millis\((\d+)\)', config)[1])
GAP = int(re.search(r'gap_spaces: (\d+)', config)[1])
assert (INITIAL, STEP, GAP) == (800, 200, 3)


@dataclass(frozen=True)
class Position:
    cid: str | None
    index: int
    row: int


def restore(items: list[str], saved: Position, rows: int) -> tuple[int, Viewport]:
    selected = items.index(saved.cid) if saved.cid in items else min(saved.index, max(0, len(items) - 1))
    view = Viewport(0, rows)
    view.restore_row(selected, saved.row, len(items))
    return selected, view


def marquee(text: str, width: int, ms: int) -> str:
    """Model for already-sanitized input; Unicode data is Python's, not Rust's."""
    if width == 0:
        return ''
    clusters = regex.findall(r'\X', text)
    if wcswidth(text) <= width:
        return text
    ring = clusters + [' '] * GAP
    offset = (max(0, ms - INITIAL) // max(1, STEP)) % len(ring)
    used = 0
    output = []
    for column in range(len(ring)):
        cluster = ring[(offset + column) % len(ring)]
        cells = wcswidth(cluster)
        assert cells >= 0
        if cells > width - used:
            break
        used += cells
        output.append(cluster)
    return ''.join(output)


def main() -> None:
    counts = {}
    # Exact viewport offsets for every legal unchanged saved view.
    exact = 0
    for length in range(1, 70):
        items = [f'cid-{i}' for i in range(length)]
        for rows in range(1, 22):
            for offset in range(max(0, length - rows) + 1):
                for selected in range(offset, min(length, offset + rows)):
                    got, view = restore(items, Position(items[selected], selected, selected - offset), rows)
                    assert got == selected and view.offset == offset
                    exact += 1
    counts['exact_source_position_round_trips'] = exact

    rng = random.Random(2026091402)
    for _ in range(50_000):
        length = rng.randrange(1, 300)
        items = [f'cid-{i}' for i in range(length)]
        rows = rng.randrange(1, 65)
        selected = rng.randrange(length)
        before = Viewport(rng.randrange(length), rows)
        before.reveal(selected, length)
        saved = Position(items[selected], selected, selected - before.offset)
        rng.shuffle(items)
        items = [cid for cid in items if rng.random() > .3]
        rows = rng.randrange(0, 80)
        got, view = restore(items, saved, rows)
        invariant(view, got, len(items))
        if saved.cid in items:
            assert items[got] == saved.cid
        else:
            assert got == min(saved.index, max(0, len(items) - 1))
    counts['mutated_deleted_reordered_resized_restorations'] = 50_000

    # Independent source identities: the same CID, different ordering/visual row.
    items = [f'cid-{i}' for i in range(100)]
    lists = {17: items, 42: list(reversed(items)), 99: items[20:] + items[:20]}
    memory = {}
    for key, index in [(17, 40), (42, 63), (99, 20)]:
        view = Viewport(0, 12)
        for selected in range(1, index + 1):
            view.follow(selected - 1, selected, len(lists[key]))
        memory[key] = Position(lists[key][index], index, index - view.offset)
    for _ in range(10_000):
        key = rng.choice(list(lists))
        saved = memory[key]
        got, view = restore(lists[key], saved, 12)
        assert lists[key][got] == saved.cid
        assert got - view.offset == saved.row
    # Simulate deletion followed by ID reuse; the deleted memory must be pruned.
    del lists[99]
    memory = {key: value for key, value in memory.items() if key in lists}
    lists[99] = items
    assert 99 not in memory
    counts['independent_playlist_switches'] = 10_000

    # Independent ASCII oracle: a window on an infinite periodic string.
    frames = 0
    for length in range(2, 45):
        text = ''.join(chr(65 + i % 26) for i in range(length))
        ring = text + ' ' * GAP
        for width in range(1, length):
            for tick in range(3 * len(ring) + 1):
                expected = ''.join(ring[(tick + i) % len(ring)] for i in range(width))
                assert marquee(text, width, INITIAL + tick * STEP) == expected
                frames += 1
    counts['ascii_marquee_frame_comparisons'] = frames
    assert marquee('ABCDEFG', 5, INITIAL + 6 * STEP) == 'G   A'
    assert marquee('ABCDEFG', 5, INITIAL + 10 * STEP) == 'ABCDE'
    assert marquee('ABCDEFG', 5, INITIAL + 11 * STEP) == 'BCDEF'
    for ms in [0, 1, 799, 800, 999]:
        assert marquee('ABCDEFG', 5, ms) == 'ABCDE'

    unicode_frames = 0
    for text in ['中e\u0301👩‍💻🇨🇳ＡXYZ', '👩‍💻中文AB', '夜航音乐播放器', 'e\u0301abcdef']:
        ring = text + ' ' * GAP
        allowed = set(regex.findall(r'\X', ring))
        for width in range(0, 25):
            for tick in range(150):
                result = marquee(text, width, INITIAL + tick * STEP)
                assert 0 <= wcswidth(result) <= width
                assert set(regex.findall(r'\X', result)) <= allowed
                assert result in ring * 2
                unicode_frames += 1
    counts['unicode_width_and_cluster_frames'] = unicode_frames

    # Modal geometry: no name is allowed to occupy more than one physical row.
    geometry = 0
    for width in [72, 73, 80, 100, 120, 160, 256]:
        for height in [16, 17, 24, 32, 48, 80]:
            inner_width = width * 80 // 100 - 2
            inner_height = min(12, height) - 2
            visible = max(0, inner_height - 3)
            for length in [0, 1, 5, 7, 8, 20, 100]:
                for selected in range(max(1, length)):
                    start = max(0, selected - max(0, visible - 1))
                    rows = list(range(start, min(length, start + visible)))
                    if length:
                        assert selected in rows
                        assert sum(index == selected for index in rows) == 1
                    assert len(rows) <= visible
                    assert visible - 1 < inner_height - 3 < inner_height - 2 < inner_height
                    assert len('j / k: select   Enter: add   Esc: cancel') <= inner_width
                    for text in ['X' * 400, '中文👩‍💻e\u0301' * 50]:
                        output = marquee(text, inner_width - 2, 8000)
                        assert 2 + wcswidth(output) <= inner_width
                    geometry += 1
    counts['picker_geometry_and_selected_row_cases'] = geometry
    print('B2 independent Python specification-model checks: PASS')
    for name, count in counts.items():
        print(f'{name}: {count:,}')
    print('NOT Rust/Cargo execution. NOT Ratatui output. NOT actual-terminal/audio validation.')
    print('Unicode model uses Python regex/wcwidth, not the locked Rust Unicode crates.')


if __name__ == '__main__':
    main()
