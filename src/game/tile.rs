use crate::ui::still_image::StillImage;
use crate::utils::preload_image::TextureManager;
use macroquad::prelude::*;

const TILES: [(&str, bool); 3] = [
    ("assets/tiles/sky_1.png", false),
    ("assets/tiles/grass_1.png", true),
    ("assets/tiles/dirt_1.png", true),
];
const SIZEF: f32 = 128.0;

pub struct Tile {
    tile_id: usize,
    collision: bool,
    img: StillImage,
    x: f32,
    y: f32,
}
impl Tile {
    pub const SIZE: i32 = 128;
    pub fn new(tile_id: usize, x: i32, y: i32, tm: &TextureManager) -> Tile {
        let img = StillImage::from_preload(
            tm.get_preload(TILES[tile_id].0).unwrap(),
            SIZEF,
            SIZEF,
            0.0,
            0.0,
            false,
            8.0,
        );
        Tile {
            tile_id,
            collision: TILES[tile_id].1,
            img,
            x: x as f32,
            y: y as f32,
        }
    }
    pub fn draw(&mut self, camera_pos: Vec2) {
        if camera_pos.x > self.x + SIZEF
            || self.x > camera_pos.x + screen_width()
            || camera_pos.y > self.y + SIZEF
            || self.y > camera_pos.y + screen_height()
        {
            return;
        }
        self.img.set_x(self.x - camera_pos.x);
        self.img.set_y(self.y - camera_pos.y);
        self.img.draw();
    }
}
