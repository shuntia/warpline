use include_dir::{Dir, include_dir};
use log::info;
use macroquad::{
    color::WHITE,
    math::Vec2,
    texture::{draw_texture_ex, Texture2D},
};

use crate::data::dt;

/// Main Character
pub mod mc;

pub static ASSETS: Dir = include_dir!("$CARGO_MANIFEST_DIR/assets");

#[derive(Clone, Debug)]
pub struct Animation {
    spf: f64,
    frames: Vec<Texture2D>,
}

impl Animation {
    pub fn draw(&self, x: f32, y: f32) {
        let time = dt();
        let frame = (time.as_secs_f64() / self.spf) as usize % self.frames.len();
        let frame = self.frames.get(frame).unwrap();
        let size = frame.size();
        let pos = Vec2::new(x - size.x * 0.5, y - size.y);
        draw_texture_ex(
            frame,
            pos.x,
            pos.y,
            WHITE,
            macroquad::texture::DrawTextureParams {
                dest_size: Some(size),
                source: None,
                rotation: 0f32,
                flip_x: false,
                flip_y: false,
                pivot: None,
            },
        );
    }

    pub fn frame_size(&self) -> Vec2 {
        self.frames
            .first()
            .map(|tex| tex.size())
            .unwrap_or(Vec2::ZERO)
    }
}
