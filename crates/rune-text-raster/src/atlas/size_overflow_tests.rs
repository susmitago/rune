//! Sizes near `u32::MAX` and masks shorter than their size are refused before they reach the
//! shelves or the page data. Release builds wrap, so the checks must not depend on overflow panics.

use super::*;

const HUGE: [u32; 5] = [ATLAS_SIZE - 1, ATLAS_SIZE, u32::MAX - 2, u32::MAX - 1, u32::MAX];

/// The next ordinary glyph still lands on the first slot, so no refused call moved the shelf.
fn assert_untouched(mut atlas: Atlas) {
    let glyph = atlas.put(1, 1, &[0xff], 0, 0).expect("ordinary glyph");
    assert_eq!((glyph.page, u32::from(glyph.x), u32::from(glyph.y)), (0, 1, 1));
}

#[test]
fn place_refuses_sizes_that_wrap() {
    let mut atlas = Atlas::new();
    for size in HUGE {
        assert_eq!(atlas.place(size, 1), None, "width {size}");
        assert_eq!(atlas.place(1, size), None, "height {size}");
        assert_eq!(atlas.place(size, size), None, "both {size}");
    }
    assert_untouched(atlas);
}

#[test]
fn place_still_accepts_the_largest_slot() {
    let mut atlas = Atlas::new();
    assert_eq!(atlas.place(ATLAS_SIZE - 2, ATLAS_SIZE - 2), Some((0, 1, 1)));
}

#[test]
fn put_refuses_huge_sizes_and_short_masks() {
    let mut atlas = Atlas::new();
    for size in HUGE {
        assert!(atlas.put(size, 1, &[], 0, 0).is_none(), "width {size}");
        assert!(atlas.put(1, size, &[], 0, 0).is_none(), "height {size}");
        assert!(atlas.put_bordered(size, &[]).is_none(), "icon {size}");
    }
    // 65536 * 65536 is 0 in `u32`.
    assert!(atlas.put(1 << 16, 1 << 16, &[], 0, 0).is_none());
    assert!(atlas.put(4, 4, &[1; 15], 0, 0).is_none());
    assert!(atlas.put_bordered(4, &[1; 15]).is_none());
    assert_untouched(atlas);
}

#[test]
fn write_bordered_leaves_the_slot_alone_when_the_size_or_mask_is_wrong() {
    let mut atlas = Atlas::new();
    let (slot, page_gen) = atlas.put_bordered(4, &[1; 16]).expect("icon slot");
    for px in [3, 5, u32::MAX - 1, u32::MAX] {
        assert!(!atlas.write_bordered(slot, page_gen, px, &[2; 25]), "px {px}");
    }
    assert!(!atlas.write_bordered(slot, page_gen, 4, &[2; 15]));
    assert!(atlas.write_bordered(slot, page_gen, 4, &[2; 16]));
}
