/*
By: <Your Name Here>
Date: 2026-12-04
Program Details: <Program Description Here>
*/

mod editor;
mod game;
mod intro;
mod ui;
mod utils;

use crate::utils::preload_image::TextureManager;
use macroquad::prelude::*;

/// Set up window settings before the app runs
fn window_conf() -> Conf {
    Conf {
        window_title: "rpg-game".to_string(),
        window_width: 1024,
        window_height: 768,
        fullscreen: true,
        high_dpi: true,
        window_resizable: false,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let tm = TextureManager::new();
    tm.preload_with_loading_screen(
        [
            //intro frames
            "assets/intro/frame_1.png",
            "assets/intro/frame_2.png",
            "assets/intro/frame_3.png",
            "assets/intro/frame_4.png",
            "assets/intro/frame_5.png",
            "assets/intro/frame_6.png",
            "assets/intro/frame_7.png",
            "assets/intro/frame_8.png",
            "assets/intro/frame_9.png",
            "assets/intro/frame_10.png",

            //tiles
            "assets/tiles/sky_1.png",
            "assets/tiles/grass_1.png",
            "assets/tiles/dirt_1.png",
            "assets/tiles/grass_2.png",
            "assets/tiles/dirt_2.png",
            "assets/tiles/grass_3.png",
            "assets/tiles/dirt_3.png",
            "assets/tiles/grass_4.png",
            "assets/tiles/grass_5.png",
            "assets/tiles/grass_6.png",
            "assets/tiles/lava_1.png",
            "assets/tiles/lava_2.png",
            "assets/tiles/plant_1.png",
            "assets/tiles/plant_2.png",
        ],
        None,
        None,
    )
    .await;
    let mut current_screen = "intro".to_string();
    let mut last_switch = get_time() - 0.02;

    loop {
        if get_time() - last_switch > 0.01 {
            current_screen = match current_screen.as_str() {
                "editor" => editor::run(&tm).await,
                "intro" => intro::run(&tm).await,
                _ => break,
            };
            last_switch = get_time();
        }
        next_frame().await;
    }
}
