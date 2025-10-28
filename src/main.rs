use std::ops::Neg;

use macroquad::prelude::*;

use crate::{
    assets::mc::IDLE, camera::GlobalCamera, data::update_dt, maincharacter::MainCharacter,
    physics::Hitbox, utils::debug_overlay,
};
mod assets;
mod camera;
mod data;
mod maincharacter;
mod physics;
mod utils;

#[macroquad::main("Warpline")]
async fn main() {
    env_logger::init();
    info!("Starting init sequence...");
    info!("Accessing assets to preload sprites...");
    info!("Loaded {:?}", *IDLE);
    info!("Finished preload! Launching loop!");
    let mut camera = GlobalCamera::new();
    let mut mc = MainCharacter::new();
    loop {
        // Before frame updates
        update_dt();
        // Keys
        if is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::Up)
            || (is_key_down(KeyCode::Up) && mc.is_on_ground())
        {
            mc.jump(400.);
        }
        if is_key_down(KeyCode::Right) {
            mc.vel.x = mc.max_speed.min(mc.vel.x + mc.speed * get_frame_time());
        }
        if is_key_down(KeyCode::Left) {
            mc.vel.x = mc
                .max_speed
                .neg()
                .max(mc.vel.x - mc.speed * get_frame_time());
        }
        clear_background(WHITE);
        camera.follow(mc.center());
        camera.update();
        set_camera(&camera.inner);
        camera.draw_grid(100.);
        camera.draw_ground(0.);
        mc.update(0.92, 980.);
        mc.draw();
        let overlay = format!(
            "camera target: ({:.1}, {:.1})\ncamera scale: {:.2}\nplayer pos: ({:.1}, {:.1})\nplayer vel: ({:.1}, {:.1})\nplayer ground offset: {:.2}",
            camera.inner.target.x,
            camera.inner.target.y,
            camera.scale,
            mc.pos.x,
            mc.pos.y,
            mc.vel.x,
            mc.vel.y,
            mc.bottom(),
        );
        set_default_camera();
        debug_overlay(&overlay);
        next_frame().await;
    }
}
