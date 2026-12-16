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
mod level1;
mod start;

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
            // "assets/intro/frame_1.png",
            // "assets/intro/frame_2.png",
            // "assets/intro/frame_3.png",
            // "assets/intro/frame_4.png",
            // "assets/intro/frame_5.png",
            // "assets/intro/frame_6.png",
            // "assets/intro/frame_7.png",
            // "assets/intro/frame_8.png",
            // "assets/intro/frame_9.png",
            // "assets/intro/frame_10.png",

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
            "assets/tiles/lava_1.png",
            "assets/tiles/lava_2.png",
            "assets/tiles/plant_1.png",
            "assets/tiles/plant_2.png",
            "assets/tiles/stone_1.png",
            "assets/tiles/stone_2.png",
            "assets/tiles/stone_3.png",
            "assets/tiles/stone_4.png",
            "assets/tiles/stone_5.png",
            "assets/tiles/stone_6.png",
            "assets/tiles/stone_7.png",
            "assets/tiles/stone_8.png",
            "assets/tiles/stone_9.png",
            "assets/tiles/stone_10.png",
            "assets/tiles/stone_11.png",
            //placeholder tiles
            "assets/tiles/slime.png",
            "assets/tiles/crab.png",

            //enemy sprites
            "assets/slime/normal.png",
            "assets/slime/stretch.png",
            "assets/slime/squish.png",
            "assets/crab/walk_1.png",
            "assets/crab/walk_2.png",

            //start screen
            "assets/start_screen.png",
            "assets/title.png",

            //player sprites
            "assets/player/idle.png",
            "assets/player/walk1.png",
            "assets/player/walk2.png",
            "assets/player/walk3.png",
            "assets/player/fall.png",
            "assets/player/jump.png",
            "assets/player/attack.png",
            "assets/player/idlef.png",
            "assets/player/walk1f.png",
            "assets/player/walk2f.png",
            "assets/player/walk3f.png",
            "assets/player/fallf.png",
            "assets/player/jumpf.png",
            "assets/player/attackf.png",
        ],
        None,
        None,
    ).await;
    let mut current_screen = "level1".to_string();
    let mut last_switch = get_time() - 0.02;

    loop {
        if get_time() - last_switch > 0.01 {
            current_screen = match current_screen.as_str() {
                "editor" => editor::run(&tm).await,
                "intro" => intro::run(&tm).await,
                "level1" => level1::run(&tm).await,
                "start" => start::run(&tm).await,
                _ => break,
            };
            last_switch = get_time();
        }
        next_frame().await;
    }
}
