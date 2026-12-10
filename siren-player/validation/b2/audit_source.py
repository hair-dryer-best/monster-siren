#!/usr/bin/env python3
"""Scope and limited lexical audit. This is NOT a Rust parser or compiler.

Usage: python validation/b2/audit_source.py /path/to/siren-player-B-lyrics-spacing.zip
Requires Pygments. Run from any directory; outputs JSON to stdout.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
from zipfile import ZipFile

from pygments.lexers import RustLexer
from pygments.token import Comment, Error, String

ROOT = Path(__file__).resolve().parents[2]
ALLOWED_PRODUCTION = {
    'src/app.rs', 'src/config.rs', 'src/model.rs',
    'src/ui/popup.rs', 'src/ui/scrolling_text.rs',
}
EXPECTED_NEW_TESTS = {'tests/source_memory.rs', 'tests/marquee.rs', 'tests/playlist_picker.rs'}
EXPECTED_UPDATED_TESTS = {'tests/interaction.rs', 'tests/browser_navigation.rs'}


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('baseline', type=Path)
    args = parser.parse_args()
    with ZipFile(args.baseline) as z:
        assert z.testzip() is None
        base = {name.removeprefix('siren-player/'): z.read(name)
                for name in z.namelist() if not name.endswith('/')}
    current = {p.relative_to(ROOT).as_posix(): p.read_bytes() for p in ROOT.rglob('*')
               if p.is_file() and '__pycache__' not in p.parts}
    modified = sorted(k for k in base if k in current and base[k] != current[k])
    missing = sorted(set(base) - set(current))
    added = sorted(set(current) - set(base))
    assert not missing, missing
    production = {k for k in modified + added if k.startswith('src/')}
    assert production == ALLOWED_PRODUCTION, production
    assert {k for k in added if k.startswith('tests/')} == EXPECTED_NEW_TESTS
    assert {k for k in modified if k.startswith('tests/')} == EXPECTED_UPDATED_TESTS
    protected = [k for k in base if k in ['Cargo.toml', 'Cargo.lock']
                 or k.startswith(('migrations/', 'examples/', 'scripts/', 'tests/fixtures/'))
                 or (k.startswith('src/') and k not in ALLOWED_PRODUCTION)]
    assert all(current[k] == base[k] for k in protected)
    assert current['src/model.rs'].decode().replace('Eq, Hash, Serialize', 'Eq, Serialize') == base['src/model.rs'].decode()
    # Verify the Player Bar and navigation geometry were not edited as a side effect.
    for filename in ['src/ui/player_bar.rs', 'src/viewport.rs', 'src/ui/browser.rs', 'src/ui/mod.rs']:
        assert current[filename] == base[filename]
    layout = lambda data: data.decode().split('pub struct ScrollConfig')[0]
    assert layout(current['src/config.rs']) == layout(base['src/config.rs'])

    rust_files = sorted(k for k in current if k.endswith('.rs'))
    failures = []
    for filename in rust_files:
        stack = []
        for pos, token, text in RustLexer().get_tokens_unprocessed(current[filename].decode()):
            if token in Comment or token in String:
                continue
            if token in Error:
                failures.append([filename, pos, 'lexer error', repr(text)])
            for ch in text:
                if ch in '([{':
                    stack.append((ch, pos))
                elif ch in ')]}':
                    if not stack or stack[-1][0] != {')': '(', ']': '[', '}': '{'}[ch]:
                        failures.append([filename, pos, 'unmatched delimiter', ch])
                    else:
                        stack.pop()
        if stack:
            failures.append([filename, 'unclosed delimiters', stack])
    assert not failures, failures
    count_tests = lambda names: sum(len(re.findall(rb'#\[test\]', current[k])) for k in names)
    report = {
        'variant': 'B2',
        'baseline': args.baseline.name,
        'baseline_zip_sha256': sha(args.baseline.read_bytes()),
        'scope_check': 'PASS',
        'source_files_modified_from_B': sorted(production),
        'protected_files_byte_identical_to_B': sorted(protected),
        'model_change': 'Only derive(Hash) on PlaybackSource and BrowserMode; fields/serde unchanged',
        'rust_lexical_delimiter_check': 'PASS; NOT a parser, type check, rustfmt, or compilation',
        'rust_files_lexically_checked': len(rust_files),
        'rust_tests_total_not_executed': count_tests(rust_files),
        'new_rust_tests_not_executed': count_tests(EXPECTED_NEW_TESTS),
        'new_test_files': sorted(EXPECTED_NEW_TESTS),
        'existing_test_files_updated_for_requested_behavior': sorted(EXPECTED_UPDATED_TESTS),
        'rust_compilation_tests_clippy_rustfmt': 'NOT RUN: no Rust toolchain',
        'actual_terminal_and_audio_validation': 'NOT RUN',
        'code_and_test_sha256': {k: sha(current[k]) for k in rust_files},
    }
    print(json.dumps(report, indent=2, ensure_ascii=False))


if __name__ == '__main__':
    main()
