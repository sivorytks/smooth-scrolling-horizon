// SPDX-License-Identifier: GPL-3.0-only
fn title_wheel_end(game: &mut Game<'_>) {
    if let Some(title) = &mut game.title {
        crate::game::options::smooth_lists::end_title_wheel(title);
    }
}
