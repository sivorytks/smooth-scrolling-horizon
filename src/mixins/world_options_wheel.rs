// SPDX-License-Identifier: GPL-3.0-only
fn world_options_wheel(game: &mut Game<'_>, delta: f32) -> std::ops::ControlFlow<()> {
    if crate::game::smooth_edit_box::world_options_wheel(game, delta) {
        std::ops::ControlFlow::Break(())
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
