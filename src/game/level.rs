use macroquad::prelude::*;

use crate::game::tile::Tile;
use crate::utils::preload_image::TextureManager;
pub struct Level {
    camera_pos: Vec2,
    tiles: Vec<Tile>,
    size_x: i32,
    size_y: i32,
}
impl Level {
    pub fn new(size_x: i32, size_y: i32, tm: &TextureManager) -> Level {
        let mut tiles: Vec<Tile> = Vec::new();
        for x in 0..size_x {
            for y in 0..size_y {
                if y < 10 {
                    tiles.push(Tile::new(0, x * Tile::SIZE, y * Tile::SIZE, tm));
                } else if y < 11 {
                    tiles.push(Tile::new(1, x * Tile::SIZE, y * Tile::SIZE, tm));
                } else {
                    tiles.push(Tile::new(2, x * Tile::SIZE, y * Tile::SIZE, tm));
                }
            }
        }
        Level {
            camera_pos: Vec2::new(0.0, 0.0),
            tiles,
            size_x,
            size_y,
        }
    }
    pub fn draw(&mut self) {
        if is_key_down(KeyCode::S) {
            self.camera_pos.y += 500.0 * get_frame_time();
        }
        if is_key_down(KeyCode::D) {
            self.camera_pos.x += 500.0 * get_frame_time();
        }
        if is_key_down(KeyCode::W) {
            self.camera_pos.y -= 500.0 * get_frame_time();
        }
        if is_key_down(KeyCode::A) {
            self.camera_pos.x -= 500.0 * get_frame_time();
        }
        self.camera_pos.x = self.camera_pos.x.max(0.0);
        self.camera_pos.x = self
            .camera_pos
            .x
            .min((self.size_x * Tile::SIZE) as f32 - screen_width());
        self.camera_pos.y = self.camera_pos.y.max(0.0);
        self.camera_pos.y = self
            .camera_pos
            .y
            .min((self.size_y * Tile::SIZE) as f32 - screen_height());
        for i in &mut self.tiles {
            i.draw(self.camera_pos);
        }
    }
}
