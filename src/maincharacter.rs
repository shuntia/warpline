use macroquad::{
    math::{Rect, Vec2},
    time::get_frame_time,
};

use crate::{assets::mc::IDLE, physics::Hitbox};

const GROUND_EPSILON: f32 = 0.1;

#[derive(Debug)]
pub struct MainCharacter {
    pub pos: Vec2,
    pub vel: Vec2,
    pub speed: f32,
    pub max_speed: f32,
    size: Vec2,
}

impl MainCharacter {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn draw(&self) {
        IDLE.draw(self.pos.x, self.pos.y);
    }
    pub fn update(&mut self, slowdown: f32, gravity: f32) {
        let dt = get_frame_time();
        self.vel.x *= slowdown.powf(dt * 60.0);
        self.vel.y += gravity * dt;
        self.pos += self.vel * dt;

        let bottom = self.bottom();
        if bottom > 0. {
            self.pos.y -= bottom;
            if self.vel.y > 0. {
                self.vel.y = 0.;
            }
        }
    }

    pub fn is_on_ground(&self) -> bool {
        self.bottom() >= -GROUND_EPSILON
    }

    pub fn jump(&mut self, strength: f32) {
        if self.is_on_ground() {
            self.vel.y = -strength.abs();
        }
    }
}

impl Default for MainCharacter {
    fn default() -> Self {
        Self {
            pos: Vec2::new(0., -150.),
            vel: Vec2::ZERO,
            speed: 1000.,
            max_speed: 5000.,
            size: IDLE.frame_size(),
        }
    }
}

impl crate::physics::Hitbox for MainCharacter {
    fn hitbox(&self) -> Rect {
        Rect::new(
            self.pos.x - self.size.x * 0.5,
            self.pos.y - self.size.y,
            self.size.x,
            self.size.y,
        )
    }
}
