// SPDX-License-Identifier: GPL-3.0-only
fn options_draw_end(original: (), game: &mut Game<'_>) {
    crate::game::smooth_edit_box::end_options_frame(game);
    original
}
