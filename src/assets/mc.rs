use std::sync::LazyLock;

use macroquad::{
    prelude::ImageFormat,
    texture::{FilterMode, Texture2D},
};

use crate::assets::{ASSETS, Animation};

/// Idle animation
pub static IDLE: LazyLock<Animation> = LazyLock::new(|| Animation {
    frames: ASSETS
        .files()
        .filter_map(|el| {
            if el
                .path()
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .contains("idle")
            {
                let texture =
                    Texture2D::from_file_with_format(el.contents(), Some(ImageFormat::Png));
                texture.set_filter(FilterMode::Nearest);
                Some(texture)
            } else {
                None
            }
        })
        .collect(),
    spf: 0.3,
});
