use macroquad::math::{Rect, Vec2};

pub trait Hitbox {
    fn hitbox(&self) -> Rect;

    fn bottom(&self) -> f32 {
        let rect = self.hitbox();
        rect.y + rect.h
    }

    fn center(&self) -> Vec2 {
        let rect = self.hitbox();
        Vec2::new(rect.x + rect.w * 0.5, rect.y + rect.h * 0.5)
    }
}
