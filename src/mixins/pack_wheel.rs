// SPDX-License-Identifier: GPL-3.0-only
fn pack_wheel(game: &mut Game<'_>, amount: f32) -> std::ops::ControlFlow<Result<()>> {
    if crate::game::smooth_edit_box::options_wheel(game, amount)
        || crate::game::options::smooth_lists::wheel_options(&mut game.ui.options, game.cursor, amount)
    {
        std::ops::ControlFlow::Break(Ok(()))
    } else {
        crate::game::options::smooth_lists::classic_start(game, amount);
        std::ops::ControlFlow::Continue(())
    }
}
