//! Title and settings screens, including their touch-sized hit targets.

use super::common::{draw_menu_button, MUTED, TEXT};
use super::types::TitleActions;
use crate::data::GameData;
use macroquad::prelude::*;
use macroquad_toolkit::ui::draw_text_centered_in_box;

fn draw_title_background(title_texture: Option<&Texture2D>, data: &GameData) {
    let width = screen_width();
    let height = screen_height();
    clear_background(Color::new(0.02, 0.018, 0.016, 1.0));

    if let Some(texture) = title_texture {
        let scale = (width / texture.width()).max(height / texture.height());
        let dest_size = vec2(texture.width() * scale, texture.height() * scale);
        let dest_x = (width - dest_size.x) * 0.5;
        let dest_y = (height - dest_size.y) * 0.5;
        draw_texture_ex(
            texture,
            dest_x,
            dest_y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(dest_size),
                ..Default::default()
            },
        );
        draw_rectangle(0.0, 0.0, width, height, Color::new(0.0, 0.0, 0.0, 0.10));
    } else {
        draw_text_centered_in_box(
            data.text("title_name"),
            0.0,
            height * 0.22,
            width,
            120.0,
            72.0,
            TEXT,
        );
    }

    let band_h = 170.0_f32.min(height * 0.28);
    draw_rectangle(
        0.0,
        height - band_h,
        width,
        band_h,
        Color::new(0.02, 0.018, 0.016, 0.78),
    );
    draw_rectangle(
        0.0,
        height - band_h,
        width,
        1.0,
        Color::new(0.80, 0.50, 0.25, 0.55),
    );
}

fn title_button_layout(width: f32, height: f32) -> TitleActions {
    let gap = 16.0;
    if width >= 860.0 {
        let button_w = ((width - 96.0 - gap * 3.0) / 4.0).clamp(168.0, 250.0);
        let total_w = button_w * 4.0 + gap * 3.0;
        let start_x = (width - total_w) * 0.5;
        let y = height - 108.0;
        return TitleActions {
            new_game: Rect::new(start_x, y, button_w, 54.0),
            load_game: Rect::new(start_x + (button_w + gap), y, button_w, 54.0),
            settings: Rect::new(start_x + (button_w + gap) * 2.0, y, button_w, 54.0),
            exit: Rect::new(start_x + (button_w + gap) * 3.0, y, button_w, 54.0),
        };
    }

    let button_w = (width - 64.0).clamp(220.0, 320.0);
    let button_h = 48.0;
    let start_x = (width - button_w) * 0.5;
    let start_y = (height - (button_h * 4.0 + gap * 3.0) - 24.0).max(120.0);
    TitleActions {
        new_game: Rect::new(start_x, start_y, button_w, button_h),
        load_game: Rect::new(start_x, start_y + (button_h + gap), button_w, button_h),
        settings: Rect::new(
            start_x,
            start_y + (button_h + gap) * 2.0,
            button_w,
            button_h,
        ),
        exit: Rect::new(
            start_x,
            start_y + (button_h + gap) * 3.0,
            button_w,
            button_h,
        ),
    }
}

fn draw_quiet_menu_button(rect: Rect, text: &str) {
    let hovered = rect.contains(vec2(mouse_position().0, mouse_position().1));
    let fill = if hovered {
        Color::new(0.16, 0.14, 0.13, 0.92)
    } else {
        Color::new(0.06, 0.055, 0.052, 0.72)
    };
    let border = if hovered {
        Color::new(0.78, 0.52, 0.30, 1.0)
    } else {
        Color::new(0.42, 0.36, 0.32, 0.85)
    };
    macroquad_toolkit::ui::draw_surface(
        rect,
        &macroquad_toolkit::ui::SurfaceStyle::new(fill).with_border(1.0, border),
    );
    draw_text_centered_in_box(
        text,
        rect.x + 8.0,
        rect.y,
        rect.w - 16.0,
        rect.h,
        (rect.h * 0.34).clamp(16.0, 20.0),
        if hovered { TEXT } else { MUTED },
    );
}

pub fn draw_title_screen(
    title_texture: Option<&Texture2D>,
    status_message: &str,
    data: &GameData,
) -> TitleActions {
    let width = screen_width();
    let height = screen_height();
    draw_title_background(title_texture, data);

    let actions = title_button_layout(width, height);

    // The house's public promise: warm and welcoming on first read, and only
    // later — once the player learns what the Lounge is for — quietly sinister.
    draw_text_centered_in_box(
        data.text("title_promise"),
        24.0,
        actions.new_game.y - 76.0,
        width - 48.0,
        26.0,
        19.0,
        LIGHTGRAY,
    );

    if !status_message.is_empty() {
        draw_text_centered_in_box(
            status_message,
            24.0,
            actions.new_game.y - 42.0,
            width - 48.0,
            28.0,
            19.0,
            LIGHTGRAY,
        );
    }

    draw_menu_button(actions.new_game, data.text("menu_new_game"));
    draw_menu_button(actions.load_game, data.text("menu_load_game"));
    draw_quiet_menu_button(actions.settings, data.text("menu_settings"));
    draw_quiet_menu_button(actions.exit, data.text("menu_exit"));

    actions
}
