// SPDX-License-Identifier: GPL-3.0-only
fn station_wheel_end(original: (), game: &mut Game<'_>) {
    let is_controller = game.pad_stick_scroll();
    if let Some(s) = game.station.as_mut()
        && s.kind == Kind::Stonecutter
        && let Some(next) = crate::game::smooth_universal::pool_end_input(
            crate::game::smooth_universal::SLOT_PRIMARY,
            f64::from(s.scroll),
            is_controller,
        )
    {
        s.stonecutter_scroll_to(next as f32);
    }
    original
}
