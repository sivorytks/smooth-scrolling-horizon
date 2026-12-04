// SPDX-License-Identifier: GPL-3.0-only
fn station_frame(game: &mut Game<'_>) {
    if let Some(s) = game.station.as_mut() {
        let owner = std::ptr::from_ref(&*s).addr();
        if s.kind == Kind::Loom && s.loom.display && s.loom.offscreen_rows() > 0 {
            let next = crate::game::smooth_universal::pool_frame(
                smooth_scrolling_core::universal_scroll::ContainerKey::new(
                    crate::game::smooth_universal::KIND_LOOM,
                    owner,
                    0,
                ),
                f64::from(s.loom.scroll),
                0.0,
                1.0,
                s.loom.scrolling,
                false,
                smooth_scrolling_core::universal_scroll::ScrollDomain::Vanilla,
            );
            s.loom.scroll = (next as f32).clamp(0.0, 1.0);
            s.loom.start_row = s.loom.row_for(s.loom.scroll);
        } else if s.kind == Kind::Stonecutter && s.stonecutter_scrolls() {
            let next = crate::game::smooth_universal::pool_frame(
                smooth_scrolling_core::universal_scroll::ContainerKey::new(
                    crate::game::smooth_universal::KIND_STONECUTTER,
                    owner,
                    0,
                ),
                f64::from(s.scroll),
                0.0,
                1.0,
                s.scrolling,
                false,
                smooth_scrolling_core::universal_scroll::ScrollDomain::Vanilla,
            );
            s.stonecutter_scroll_to(next as f32);
        }
    }
}
