use std::ops::{Deref, DerefMut};

use macroquad::{
    camera::Camera2D,
    color::{DARKGRAY, LIGHTGRAY},
    math::{Rect, Vec2},
    shapes::draw_line,
    window::{screen_height, screen_width},
};

#[derive(Clone, Copy, Debug)]
pub enum Easing {
    Linear { factor: f32 },
    Pow2Out { factor: f32 },
    SmoothStep { factor: f32 },
}

impl Easing {
    const DEFAULT_FACTOR: f32 = 0.2;

    pub fn linear(factor: f32) -> Self {
        Self::Linear {
            factor: factor.clamp(0.0, 1.0),
        }
    }

    pub fn pow2_out(factor: f32) -> Self {
        Self::Pow2Out {
            factor: factor.clamp(0.0, 1.0),
        }
    }

    pub fn smooth_step(factor: f32) -> Self {
        Self::SmoothStep {
            factor: factor.clamp(0.0, 1.0),
        }
    }

    pub fn step(self, current: Vec2, target: Vec2) -> Vec2 {
        let factor = match self {
            Self::Linear { factor } => factor,
            Self::Pow2Out { factor } => {
                let t = factor;
                1.0 - (1.0 - t).powi(2)
            }
            Self::SmoothStep { factor } => {
                let t = factor;
                t * t * (3.0 - 2.0 * t)
            }
        };

        current.lerp(target, factor)
    }
}

impl Default for Easing {
    fn default() -> Self {
        Self::SmoothStep {
            factor: Self::DEFAULT_FACTOR,
        }
    }
}

pub struct GlobalCamera {
    pub inner: Camera2D,
    pub target: Vec2,
    viewport_size: Vec2,
    pub scale: f32,
    pub easing: Easing,
}

impl Deref for GlobalCamera {
    type Target = Camera2D;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl DerefMut for GlobalCamera {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

impl GlobalCamera {
    pub fn new() -> Self {
        let scale = 2.0;
        let aspect = screen_height() / screen_width();
        let width = 1000. / scale;
        let height = width * aspect;
        let mut inner =
            Camera2D::from_display_rect(Rect::new(-width * 0.5, -height * 0.5, width, height));
        inner.zoom *= scale;
        inner.zoom.y *= -1.0;
        Self {
            inner,
            target: Vec2::ZERO,
            viewport_size: Vec2::new(width, height),
            scale,
            easing: Easing::default(),
        }
    }

    pub fn set_scale(&mut self, scale: f32) {
        if (scale - self.scale).abs() < f32::EPSILON {
            return;
        }
        self.scale = scale.max(0.01);
        self.rebuild_projection();
    }

    fn rebuild_projection(&mut self) {
        let aspect = screen_height() / screen_width();
        let width = 1000. / self.scale;
        let height = width * aspect;
        self.viewport_size = Vec2::new(width, height);

        let mut inner =
            Camera2D::from_display_rect(Rect::new(-width * 0.5, -height * 0.5, width, height));
        inner.zoom *= self.scale;
        inner.zoom.y *= -1.0;
        inner.target = self.inner.target;
        inner.offset = self.inner.offset;
        self.inner = inner;
    }

    pub fn follow(&mut self, coords: Vec2) {
        self.target = coords
    }

    pub fn update(&mut self) {
        self.inner.target = self.easing.step(self.inner.target, self.target);
    }

    pub fn set_easing(&mut self, easing: Easing) {
        self.easing = easing;
    }

    pub fn draw_grid(&self, spacing: f32) {
        let half = self.viewport_size * 0.5;
        let min = self.inner.target - half;
        let max = self.inner.target + half;

        let start_x = (min.x / spacing).floor() * spacing;
        let end_x = (max.x / spacing).ceil() * spacing;
        let start_y = (min.y / spacing).floor() * spacing;
        let end_y = (max.y / spacing).ceil() * spacing;

        let mut x = start_x;
        while x <= end_x {
            draw_line(x, min.y, x, max.y, 1.0, LIGHTGRAY);
            x += spacing;
        }

        let mut y = start_y;
        while y <= end_y {
            draw_line(min.x, y, max.x, y, 1.0, LIGHTGRAY);
            y += spacing;
        }
    }

    pub fn draw_ground(&self, y: f32) {
        let half = self.viewport_size * 0.5;
        let min = self.inner.target - half;
        let max = self.inner.target + half;

        if y < min.y || y > max.y {
            return;
        }

        draw_line(min.x, y, max.x, y, 4.0, DARKGRAY);
    }
}
