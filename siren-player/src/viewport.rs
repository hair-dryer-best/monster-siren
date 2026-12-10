//! Browser viewport state, independent of rendering and playback.
use crate::config::BROWSER_SCROLL_MARGIN_DIVISOR;

/// Keep the first visible item separate from the selected item. Scrolling only
/// follows movement in that direction, so reversing direction does not jump.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BrowserViewport {
    offset: usize,
    rows: usize,
}

impl BrowserViewport {
    pub fn offset(&self) -> usize {
        self.offset
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    /// A read-only safety clamp for rendering, including callers which have not
    /// yet prepared the viewport for a new terminal size.
    pub fn visible_offset(&self, selected: usize, len: usize, rows: usize) -> usize {
        if rows == 0 || len == 0 {
            return 0;
        }
        let selected = selected.min(len - 1);
        let max_offset = len.saturating_sub(rows);
        let mut offset = self.offset.min(max_offset);
        if selected < offset {
            offset = selected;
        } else if selected - offset >= rows {
            offset = selected.saturating_sub(rows - 1);
        }
        offset.min(max_offset)
    }

    /// Resizing/rebuilding makes the selection visible but does not re-anchor
    /// it. This also preserves an explicitly restored album-list position.
    pub fn resize(&mut self, rows: usize, selected: usize, len: usize) {
        self.rows = rows;
        self.reveal(selected, len);
    }

    pub fn reveal(&mut self, selected: usize, len: usize) {
        self.offset = self.visible_offset(selected, len, self.rows);
    }

    /// A different source/search starts at the top, retaining the actual size.
    pub fn reset(&mut self) {
        self.offset = 0;
    }

    /// Down follows the lower anchor; Up follows the upper anchor. Between
    /// anchors the selection moves normally without moving the viewport.
    /// At either end, the viewport stops and the selection continues naturally.
    pub fn follow(&mut self, previous: usize, selected: usize, len: usize) {
        if self.rows == 0 || len == 0 {
            self.offset = 0;
            return;
        }
        let margin = (self.rows / BROWSER_SCROLL_MARGIN_DIVISOR).min((self.rows - 1) / 2);
        let upper = margin;
        let lower = self.rows - 1 - margin;
        if selected > previous {
            self.offset = self.offset.max(selected.saturating_sub(lower));
        } else if selected < previous {
            self.offset = self.offset.min(selected.saturating_sub(upper));
        }
        self.reveal(selected, len);
    }

    /// Restore a visual row, not just an index. If the window or list became
    /// smaller, keep the selected identity visible and avoid trailing blank rows.
    pub fn restore_row(&mut self, selected: usize, row: usize, len: usize) {
        let row = row.min(self.rows.saturating_sub(1));
        self.offset = selected.saturating_sub(row);
        self.reveal(selected, len);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downward_and_upward_anchors_leave_room_before_the_edge() {
        let mut viewport = BrowserViewport::default();
        viewport.resize(12, 0, 100);
        for selected in 1usize..100 {
            viewport.follow(selected - 1, selected, 100);
            assert_eq!(viewport.offset(), selected.saturating_sub(7).min(88));
        }
        for selected in (0usize..99).rev() {
            viewport.follow(selected + 1, selected, 100);
            assert_eq!(viewport.offset(), selected.saturating_sub(4).min(88));
        }
    }

    #[test]
    fn reversal_crosses_the_band_without_a_viewport_jump() {
        let mut viewport = BrowserViewport::default();
        viewport.resize(12, 0, 100);
        for selected in 1..=40 {
            viewport.follow(selected - 1, selected, 100);
        }
        assert_eq!(viewport.offset(), 33);
        for selected in (37..40).rev() {
            viewport.follow(selected + 1, selected, 100);
            assert_eq!(viewport.offset(), 33);
        }
        viewport.follow(37, 36, 100);
        assert_eq!(viewport.offset(), 32);
        for selected in 37..=39 {
            viewport.follow(selected - 1, selected, 100);
            assert_eq!(viewport.offset(), 32);
        }
        viewport.follow(39, 40, 100);
        assert_eq!(viewport.offset(), 33);
    }

    #[test]
    fn every_small_list_and_viewport_has_visible_selection_and_no_overscroll() {
        for len in 0usize..=48 {
            for rows in 0usize..=24 {
                let mut viewport = BrowserViewport::default();
                viewport.resize(rows, 0, len);
                let last = len.saturating_sub(1);
                for (previous, selected) in (1..=last)
                    .map(|i| (i - 1, i))
                    .chain((0..last).rev().map(|i| (i + 1, i)))
                {
                    let old_offset = viewport.offset();
                    viewport.follow(previous, selected, len);
                    if rows == 0 || len == 0 {
                        assert_eq!(viewport.offset(), 0);
                        continue;
                    }
                    assert!(viewport.offset() <= len.saturating_sub(rows));
                    assert!(viewport.offset() <= selected);
                    assert!(selected - viewport.offset() < rows);
                    if selected > previous {
                        assert!(viewport.offset() >= old_offset);
                    } else {
                        assert!(viewport.offset() <= old_offset);
                    }
                    if len <= rows {
                        assert_eq!(viewport.offset(), 0);
                    }
                }
            }
        }
    }

    #[test]
    fn restoring_and_resizing_clamps_only_when_necessary() {
        let mut viewport = BrowserViewport::default();
        viewport.resize(12, 40, 100);
        viewport.restore_row(40, 7, 100);
        assert_eq!(viewport.offset(), 33);
        viewport.resize(12, 40, 100);
        assert_eq!(viewport.offset(), 33);
        viewport.resize(5, 40, 100);
        assert_eq!(viewport.offset(), 36);
        viewport.resize(20, 40, 100);
        assert_eq!(viewport.offset(), 36);
        viewport.resize(20, 2, 3);
        assert_eq!(viewport.offset(), 0);
        viewport.resize(0, 0, 0);
        assert_eq!(viewport.offset(), 0);
    }

    #[test]
    fn stale_offsets_and_extreme_inputs_are_safely_clamped() {
        let viewport = BrowserViewport {
            offset: usize::MAX,
            rows: usize::MAX,
        };
        assert_eq!(viewport.visible_offset(usize::MAX, 0, 1), 0);
        assert_eq!(viewport.visible_offset(usize::MAX, 10, 0), 0);
        assert_eq!(viewport.visible_offset(usize::MAX, 10, 3), 7);
        assert_eq!(viewport.visible_offset(0, 10, 3), 0);
        assert_eq!(viewport.visible_offset(5, 10, usize::MAX), 0);
        assert_eq!(
            viewport.visible_offset(usize::MAX, usize::MAX, 1),
            usize::MAX - 1
        );
    }
}
