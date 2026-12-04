/*
By: <Your Name Here>
Date: 2026-12-04
Program Details: <Program Description Here>
*/

mod ui;
mod utils;
mod game;

use macroquad::prelude::*;
use game::level::Level;
use crate::utils::preload_image::TextureManager;

/// Set up window settings before the app runs
fn window_conf() -> Conf {
    Conf {
        window_title: "rpg-game".to_string(),
        window_width: 1024,
        window_height: 768,
        fullscreen: false,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let tm = TextureManager::new();
    tm.preload_with_loading_screen(["assets/tiles/sky_1.png","assets/tiles/grass_1.png","assets/tiles/dirt_1.png"], None, None).await;
    let mut level = Level::new(100, 100, &tm); 
    loop {
        clear_background(RED);

        level.draw();

        next_frame().await;
    }
}
