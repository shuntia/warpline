use macroquad::prelude::*;

pub fn debug_overlay(text: &str) {
    let mut y = 24.0;
    for line in text.lines() {
        draw_text(line, 16.0, y, 20.0, BLACK);
        y += 22.0;
    }
}
