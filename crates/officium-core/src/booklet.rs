//! Booklet imposition: half-letter pages, two to a side of a landscape Letter
//! sheet, ordered so the printed stack folds into a booklet (saddle stitch).
//!
//! Printed duplex, flipped on the short edge: sheet 1 front, sheet 1 back,
//! sheet 2 front and so on.

use typst::ecow::EcoVec;
use typst::foundations::{Content, Smart};
use typst::layout::{Abs, Frame, Point, Sides, Size};
use typst_layout::{Page, PagedDocument};

/// Page indices (0-based, `None` for a blank) per sheet side, for `pages`
/// pages padded to a multiple of four: (left, right) for each side in print
/// order.
pub(crate) fn order(pages: usize) -> Vec<(Option<usize>, Option<usize>)> {
    let n = pages.div_ceil(4).max(1) * 4;
    let page = |i: usize| (i < pages).then_some(i);
    (0..n / 4)
        .flat_map(|s| {
            let front = (page(n - 1 - 2 * s), page(2 * s));
            let back = (page(2 * s + 1), page(n - 2 - 2 * s));
            [front, back]
        })
        .collect()
}

pub(crate) fn impose(doc: &PagedDocument) -> PagedDocument {
    let pages = doc.pages();
    let half = pages
        .first()
        .map(|p| p.frame.size())
        .unwrap_or(Size::new(Abs::inches(5.5), Abs::inches(8.5)));
    let sheet = Size::new(half.x * 2.0, half.y);

    let sides: EcoVec<Page> = order(pages.len())
        .into_iter()
        .enumerate()
        .map(|(i, (left, right))| {
            let mut frame = Frame::hard(sheet);
            for (slot, index) in [(Abs::zero(), left), (half.x, right)] {
                if let Some(index) = index {
                    frame.push_frame(Point::with_x(slot), pages[index].frame.clone());
                }
            }
            Page {
                frame,
                bleed: Sides::splat(Abs::zero()),
                fill: Smart::Auto,
                numbering: None,
                supplement: Content::empty(),
                number: i as u64 + 1,
            }
        })
        .collect();

    PagedDocument::new(sides, typst::model::Document::info(doc).clone())
}

#[cfg(test)]
mod tests {
    use super::order;

    #[test]
    fn eight_pages_fold_into_two_sheets() {
        let o = |l: usize, r: usize| (Some(l - 1), Some(r - 1));
        assert_eq!(order(8), vec![o(8, 1), o(2, 7), o(6, 3), o(4, 5)]);
    }

    #[test]
    fn short_documents_pad_with_blanks_at_the_back() {
        // 5 pages: 8 slots; pages 6–8 blank (the inside and outside back cover).
        assert_eq!(
            order(5),
            vec![
                (None, Some(0)),
                (Some(1), None),
                (None, Some(2)),
                (Some(3), Some(4)),
            ]
        );
        assert_eq!(order(1), vec![(None, Some(0)), (None, None)]);
    }

    #[test]
    fn every_page_appears_once() {
        for pages in 1..=40 {
            let mut seen: Vec<usize> = order(pages)
                .into_iter()
                .flat_map(|(l, r)| [l, r])
                .flatten()
                .collect();
            seen.sort();
            assert_eq!(seen, (0..pages).collect::<Vec<_>>(), "{pages} pages");
        }
    }
}
