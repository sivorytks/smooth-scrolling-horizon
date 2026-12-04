// SPDX-License-Identifier: GPL-3.0-only
fn pack_frame(game: &mut Game<'_>) {
    let size = game.gui_size();
    crate::game::options::smooth_lists::classic_frame(&mut game.ui.options, size);
    crate::game::options::smooth_lists::frame_options(&mut game.ui.options);
    crate::game::smooth_universal::options_frame(game);
}
