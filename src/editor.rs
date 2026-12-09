
use macroquad::prelude::*;
use crate::game::level_editor::LevelEditor;
use crate::utils::preload_image::TextureManager;

pub async fn run(tm:&TextureManager) -> String {
    // let mut editor = LevelEditor::new(100, 100, &tm);
    let mut editor = LevelEditor::from_file("test.lvl", tm).await;
    loop {
        clear_background(BLUE);
        if is_key_pressed(KeyCode::Space){
            editor.save_to_file("test.lvl").await;
        }
        editor.draw(&tm);
        next_frame().await;
    }
}