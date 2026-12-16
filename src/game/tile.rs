use crate::ui::still_image::StillImage;
use crate::utils::preload_image::TextureManager;
use macroquad::prelude::*;

const TILES: [(&str, bool,bool);26] = [
    ("assets/tiles/sky_1.png", false,false),
    ("assets/tiles/grass_1.png", true,false),
    ("assets/tiles/dirt_1.png", true,false),
    ("assets/tiles/grass_2.png", true,false),
    ("assets/tiles/dirt_2.png", true,false),
    ("assets/tiles/grass_3.png", true,false),
    ("assets/tiles/grass_4.png", true,false),
    ("assets/tiles/grass_5.png", true,false),
    ("assets/tiles/dirt_3.png", true,false),
    ("assets/tiles/lava_1.png", false,true),
    ("assets/tiles/lava_2.png", false,true),
    ("assets/tiles/plant_1.png", false,false),
    ("assets/tiles/plant_2.png", false,false),
    ("assets/tiles/stone_1.png", true,false),
    ("assets/tiles/stone_2.png", true,false),
    ("assets/tiles/stone_3.png", true,false),
    ("assets/tiles/stone_4.png", true,false),
    ("assets/tiles/stone_5.png", true,false),
    ("assets/tiles/stone_6.png", true,false),
    ("assets/tiles/stone_7.png", true,false),
    ("assets/tiles/stone_8.png", true,false),
    ("assets/tiles/stone_9.png", true,false),
    ("assets/tiles/stone_10.png", true,false),
    ("assets/tiles/stone_11.png", true,false),
    ("assets/tiles/crab.png", false,false),
    ("assets/tiles/slime.png", false,false),
];
const SIZEF: f32 = 128.0;

pub struct Tile {
    tile_id: usize,
    collision: bool,
    danger:bool,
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
            danger:TILES[tile_id].2,
            x: x as f32,
            y: y as f32,
        }
    }
    pub fn get_tile_id(&self) -> usize{
        self.tile_id
    }
    pub fn set_pos(&mut self,x:i32,y:i32){
        self.x=x as f32;
        self.y=y as f32;
    }
    pub fn set_opacity(&mut self,opacity:f32){
        self.img.set_opacity(opacity);
    }
    pub fn collide(&self,x:f32,y:f32,w:f32,h:f32) -> bool{
        if !self.collision{
            return false;
        }
        self.x<x+w && self.x+SIZEF>x && self.y<y+h && self.y+SIZEF>y
    }
    pub fn collide_point(&self,x:f32,y:f32) -> bool{
        if !self.collision{
            return false;
        }
        self.x<=x && self.x+SIZEF>=x && self.y<=y && self.y+SIZEF>=y
    }
    pub fn update_tile_id(&mut self, tile_id:usize,tm: &TextureManager){
        self.img.set_preload(tm.get_preload(TILES[tile_id].0).unwrap());
        self.collision=TILES[tile_id].1;
        self.danger=TILES[tile_id].2;
        self.tile_id=tile_id;
    }
    pub fn is_slime(id:usize)->bool{
        return TILES[id].0.contains("slime");
    }
     pub fn is_crab(id:usize)->bool{
        return TILES[id].0.contains("crab");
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
