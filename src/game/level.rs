use macroquad::prelude::*;

use crate::utils::textfiles::TextFile;

use crate::game::tile::Tile;
use crate::game::slime::Slime;
use crate::utils::preload_image::TextureManager;
pub struct Level {
    camera_pos: Vec2,
    tiles: Vec<Tile>,
    size_x: i32,
    size_y: i32,
    slime:Slime
}
impl Level {
    pub async fn new(file_path: &str, tm: &TextureManager) -> Level {
         let mut tiles: Vec<Tile> = Vec::new();
        let mut result = TextFile::load_strings(file_path).await.unwrap();

        let size_x = result.len() as i32;
        let size_y = result[0].trim().split(" ").into_iter().count() as i32;
        for x in 0..size_x {
            let mut y = 0;
            for id in result[x as usize].trim().split(" ") {
                tiles.push(Tile::new(id.parse().unwrap(), x * Tile::SIZE, y * Tile::SIZE, tm));
                y += 1;
            }
        }
        Level {
            camera_pos: Vec2::new(0.0, 0.0),
            tiles,
            size_x,
            size_y,
            slime:Slime::new(vec2(4000.0, 200.0), tm)
        }
    }
    pub fn draw(&mut self,tm:&TextureManager) {
        self.camera_pos += (self.slime.pos - (self.camera_pos+Vec2::new(screen_width()/2.0, screen_height()/2.0)))/2.0;
        self.camera_pos.x = self.camera_pos.x.max(0.0);
        self.camera_pos.x = self.camera_pos.x.min((self.size_x * Tile::SIZE) as f32 - screen_width());
        self.camera_pos.y = self.camera_pos.y.max(0.0);
        self.camera_pos.y = self.camera_pos.y.min((self.size_y * Tile::SIZE) as f32 - screen_height());

        
        for i in &mut self.tiles {
            i.draw(self.camera_pos);
        }
        self.slime.draw(self.camera_pos, tm,&self.tiles);
    }
}
