use macroquad::prelude::*;
use crate::ui::still_image::StillImage;

use crate::utils::preload_image::TextureManager;

pub async fn run(tm:&TextureManager) -> String {
    let bg_img = StillImage::from_preload(tm.get_preload("assets/start_screen.png").unwrap(), screen_width(), screen_height(), 0.0, 0.0, true, 1.0);
    loop {
        clear_background(BLUE);
        bg_img.draw();
        next_frame().await;
    }
}