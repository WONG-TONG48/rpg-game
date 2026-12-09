use macroquad::prelude::*;

use crate::game::tile::Tile;
use crate::utils::preload_image::TextureManager;
use crate::utils::textfiles::TextFile;

pub struct LevelEditor {
    camera_pos: Vec2,
    tiles: Vec<Tile>,
    size_x: i32,
    size_y: i32,
    ghost_tile: Tile,
}
impl LevelEditor {
    pub fn new(size_x: i32, size_y: i32, tm: &TextureManager) -> LevelEditor {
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
        let mut ghost_tile = Tile::new(1, 0, 0, tm);
        ghost_tile.set_opacity(0.5);
        LevelEditor {
            camera_pos: Vec2::new(0.0, 0.0),
            tiles,
            size_x,
            size_y,
            ghost_tile,
        }
    }
    pub async fn from_file(file_path: &str, tm: &TextureManager) -> LevelEditor {
        let mut tiles: Vec<Tile> = Vec::new();
        let mut result = TextFile::load_strings(file_path).await.unwrap();
        // let size_x:i32 = result.remove(0).trim().parse().unwrap();
        // let size_y:i32 = result.remove(0).trim().parse().unwrap();
        let size_x = result.len() as i32;
        let size_y = result[0].trim().split(" ").into_iter().count() as i32;
        for x in 0..size_x {
            let mut y = 0;
            for id in result[x as usize].trim().split(" ") {
                tiles.push(Tile::new(id.parse().unwrap(), x * Tile::SIZE, y * Tile::SIZE, tm));
                y += 1;
            }
        }
        let mut ghost_tile = Tile::new(1, 0, 0, tm);
        ghost_tile.set_opacity(0.5);
        LevelEditor {
            camera_pos: Vec2::new(0.0, 0.0),
            tiles,
            size_x,
            size_y,
            ghost_tile,
        }
    }
    pub async fn save_to_file(&self, file_path: &str) {
        let mut data: Vec<String> = Vec::new();
        for x in 0..self.size_x {
            let mut column = String::new();
            for y in 0..self.size_y {
                column += format!("{} ", self.tiles[(x * self.size_x + y) as usize].get_tile_id().to_string()).as_str();
            }
            data.push(column);
        }
        let result = TextFile::save_strings(file_path, data).await;
        if let Err(e) = result {
            println!("Error saving level: {}", e);
        }
    }
    pub fn draw(&mut self, tm: &TextureManager) {
        if is_key_down(KeyCode::S) {
            self.camera_pos.y += 700.0 * get_frame_time();
        }
        if is_key_down(KeyCode::D) {
            self.camera_pos.x += 700.0 * get_frame_time();
        }
        if is_key_down(KeyCode::W) {
            self.camera_pos.y -= 700.0 * get_frame_time();
        }
        if is_key_down(KeyCode::A) {
            self.camera_pos.x -= 700.0 * get_frame_time();
        }
        self.camera_pos.x = self.camera_pos.x.max(0.0);
        self.camera_pos.x = self.camera_pos.x.min((self.size_x * Tile::SIZE) as f32 - screen_width());
        self.camera_pos.y = self.camera_pos.y.max(0.0);
        self.camera_pos.y = self.camera_pos.y.min((self.size_y * Tile::SIZE) as f32 - screen_height());
        self.ghost_tile.set_pos(
            (mouse_position().0 + self.camera_pos.x) as i32 / Tile::SIZE * Tile::SIZE,
            (mouse_position().1 + self.camera_pos.y) as i32 / Tile::SIZE * Tile::SIZE,
        );
        let mouse_tile = ((mouse_position().0 + self.camera_pos.x) as i32 / Tile::SIZE * self.size_x
            + (mouse_position().1 + self.camera_pos.y) as i32 / Tile::SIZE) as usize;

        if is_mouse_button_down(MouseButton::Left) && self.tiles[mouse_tile].get_tile_id() != self.ghost_tile.get_tile_id() {
            self.tiles[mouse_tile].update_tile_id(self.ghost_tile.get_tile_id(), tm);
        } else if is_mouse_button_down(MouseButton::Right) && self.tiles[mouse_tile].get_tile_id() != 0 {
            self.tiles[mouse_tile].update_tile_id(0, tm);
        } else if is_mouse_button_pressed(MouseButton::Middle) && self.tiles[mouse_tile].get_tile_id() != self.ghost_tile.get_tile_id() {
            self.ghost_tile.update_tile_id(self.tiles[mouse_tile].get_tile_id(), tm);
        }
        for i in &mut self.tiles {
            i.draw(self.camera_pos);
        }
        self.ghost_tile.draw(self.camera_pos);
    }
}
