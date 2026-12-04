// SPDX-License-Identifier: GPL-3.0-only
fn station_wheel_start(game: &mut Game<'_>) {
    let is_controller = game.pad_stick_scroll();
    if let Some(s) = game.station.as_mut()
        && s.kind == Kind::Stonecutter
        && s.stonecutter_scrolls()
    {
        let owner = std::ptr::from_ref(&*s).addr();
        if let Some(working) = crate::game::smooth_universal::pool_begin_input(
            crate::game::smooth_universal::SLOT_PRIMARY,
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
            is_controller,
        ) {
            s.stonecutter_scroll_to(working as f32);
        }
    }
}
