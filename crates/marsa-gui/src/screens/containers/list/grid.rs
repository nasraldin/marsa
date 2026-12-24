//! Translate between table rows and packed card rows without retaining a
//! second inventory. Expanded headings are represented by card footers.
//! A collapsed group occupies one slot with its own expansion control.
use super::*;
use marsa_ui::gpui::{ScrollStrategy, UniformListScrollHandle};

#[derive(Default)]
pub(super) struct CardIndex {
    // (table index, number of card slots before this heading)
    skipped: Vec<(usize, usize)>,
}

impl CardIndex {
    pub(super) fn skip_heading(&mut self, index: usize) {
        self.skipped.push((index, index - self.skipped.len()));
    }

    pub(super) fn table_index(&self, slot: usize) -> usize {
        slot + self.skipped.partition_point(|&(_, before)| before <= slot)
    }

    fn slot(&self, index: usize) -> usize {
        index - self.skipped.partition_point(|&(table, _)| table < index)
    }
}

#[derive(Default)]
pub(in crate::screens::containers) struct Viewport {
    pub(in crate::screens::containers) rows: usize,
    columns: usize,
    height: f32,
    anchor: usize,
}

impl Viewport {
    pub(super) fn update(
        &mut self,
        scroll: &UniformListScrollHandle,
        index: &CardIndex,
        count: usize,
        columns: usize,
        height: f32,
    ) -> usize {
        let rows = if columns == 0 {
            count
        } else {
            index.slot(count).div_ceil(columns)
        };
        if PREVIEW
            && self.rows > 0
            && rows > 0
            && (self.columns != columns || self.height != height)
        {
            let prior = scroll.0.borrow();
            if prior.deferred_scroll_to_item.is_none() {
                let top = (-f32::from(prior.base_handle.offset().y) / self.height).floor() as usize;
                drop(prior);
                self.anchor = if self.columns == 0 {
                    top
                } else if index.slot(self.anchor) / self.columns == top {
                    // A card row contains several resources. Keep the exact
                    // anchor through a round trip if the user hasn't scrolled.
                    self.anchor
                } else {
                    index.table_index(top * self.columns)
                };
                let next = index
                    .slot(self.anchor)
                    .checked_div(columns)
                    .unwrap_or(self.anchor);
                scroll.scroll_to_item_strict(next.min(rows - 1), ScrollStrategy::Top);
            }
        }
        self.columns = columns;
        self.height = height;
        self.rows = rows;
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_and_table_positions_round_trip_past_headings() {
        let mut index = CardIndex::default();
        // Two expanded groups, then a collapsed group which remains a card.
        index.skip_heading(0);
        index.skip_heading(5);
        for (slot, table) in [1, 2, 3, 4, 6, 7, 8].into_iter().enumerate() {
            assert_eq!(index.table_index(slot), table);
            assert_eq!(index.slot(table), slot);
        }
        assert_eq!(index.slot(9), 7);
        assert_eq!(index.slot(5), 4);
    }

    #[cfg(feature = "design-preview")]
    #[test]
    fn changing_density_and_packing_preserves_the_resource_anchor() {
        use marsa_ui::gpui::point;

        let mut index = CardIndex::default();
        index.skip_heading(0);
        let scroll = UniformListScrollHandle::new();
        let mut viewport = Viewport::default();
        viewport.update(&scroll, &index, 501, 0, 48.);
        scroll
            .0
            .borrow()
            .base_handle
            .set_offset(point(px(0.), px(-48. * 38.)));
        assert_eq!(viewport.update(&scroll, &index, 501, 3, 208.), 167);
        assert_eq!(
            scroll
                .0
                .borrow_mut()
                .deferred_scroll_to_item
                .take()
                .unwrap()
                .item_index,
            12
        );
        scroll
            .0
            .borrow()
            .base_handle
            .set_offset(point(px(0.), px(-208. * 12.)));
        viewport.update(&scroll, &index, 501, 0, 36.);
        assert_eq!(
            scroll
                .0
                .borrow_mut()
                .deferred_scroll_to_item
                .take()
                .unwrap()
                .item_index,
            38
        );
    }
}
