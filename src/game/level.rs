use image::imageops::tile;
use macroquad::prelude::*;

use crate::utils::textfiles::TextFile;

use crate::game::crab::Crab;
use crate::game::player::Player;
use crate::game::slime::Slime;
use crate::game::tile::Tile;
use crate::utils::preload_image::TextureManager;
pub struct Level {
    camera_pos: Vec2,
    tiles: Vec<Tile>,
    size_x: i32,
    size_y: i32,
    player: Player,
    slimes: Vec<Slime>,
    crabs: Vec<Crab>,
}

impl Level {
    pub async fn new(file_path: &str, tm: &TextureManager) -> Level {
        let mut tiles: Vec<Tile> = Vec::new();
        let mut result = TextFile::load_strings(file_path).await.unwrap();
        let mut slimes: Vec<Slime> = Vec::new();
        let mut crabs: Vec<Crab> = Vec::new();

        let size_x = result.len() as i32;
        let size_y = result[0].trim().split(" ").into_iter().count() as i32;
        for x in 0..size_x {
            let mut y = 0;
            for id in result[x as usize].trim().split(" ") {
                let tile_id = id.parse().unwrap();
                if x==0{
                    tiles.push(Tile::new(13, x * Tile::SIZE, y * Tile::SIZE, tm));
                }
                else if Tile::is_crab(tile_id) {
                    tiles.push(Tile::new(0, x * Tile::SIZE, y * Tile::SIZE, tm));
                    crabs.push(Crab::new(Vec2::new((x * Tile::SIZE) as f32, (y * Tile::SIZE) as f32), tm));
                } else if Tile::is_slime(tile_id) {
                    tiles.push(Tile::new(0, x * Tile::SIZE, y * Tile::SIZE, tm));
                    slimes.push(Slime::new(Vec2::new((x * Tile::SIZE) as f32, (y * Tile::SIZE) as f32), tm));
                } else {
                    tiles.push(Tile::new(tile_id, x * Tile::SIZE, y * Tile::SIZE, tm));
                }
                y += 1;
            }
        }
        Level {
            camera_pos: Vec2::new(0.0, 0.0),
            tiles,
            size_x,
            size_y,
            player: Player::new(vec2(4000.0, 200.0), 100.0,tm),
            slimes,
            crabs,
        }
    }
    pub fn draw(&mut self, tm: &TextureManager) {
        self.camera_pos += (self.player.get_pos() - (self.camera_pos + Vec2::new(screen_width() / 2.0, screen_height() / 2.0))) / 10.0;
        self.camera_pos.x = self.camera_pos.x.max(0.0);
        self.camera_pos.x = self.camera_pos.x.min((self.size_x * Tile::SIZE) as f32 - screen_width());
        self.camera_pos.y = self.camera_pos.y.max(0.0);
        self.camera_pos.y = self.camera_pos.y.min((self.size_y * Tile::SIZE) as f32 - screen_height());

        for i in &mut self.tiles {
            i.draw(self.camera_pos);
        }
        for i in &mut self.slimes {
            i.draw(self.camera_pos, tm, &self.tiles);
        }
        for i in &mut self.crabs {
            i.draw(self.camera_pos, tm, &self.tiles,&mut self.player);
        }
        self.player.draw(self.camera_pos, tm, &self.tiles);

    }
}
