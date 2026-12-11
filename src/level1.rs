
use macroquad::prelude::*;
use crate::game::level::Level;
use crate::utils::preload_image::TextureManager;

pub async fn run(tm:&TextureManager) -> String {
    // let mut editor = LevelEditor::new(100, 100, &tm);
    let mut level = Level::new("test.lvl", tm).await;
    loop {
        clear_background(BLUE);
        level.draw(&tm);
        next_frame().await;
    }
}