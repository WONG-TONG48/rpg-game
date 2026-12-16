use crate::game::tile::Tile;
use crate::ui::still_image::StillImage;
use crate::utils::preload_image::TextureManager;
use macroquad::prelude::*;

pub struct Crab {
    img: StillImage,
    vel: Vec2,
    pub pos: Vec2,
    hitbox: Rect,
    spirte: u8,
    walk_time:f64
}
impl Crab {
    pub fn new(pos: Vec2, tm: &TextureManager) -> Crab {
        Crab {
            img: StillImage::from_preload(tm.get_preload("assets/crab/walk_1.png").unwrap(), Tile::SIZE as f32, Tile::SIZE as f32 / 1.5, 0.0, 0.0, true, 1.0),
            vel: Vec2::new(-1.0, 0.0),
            pos,
            hitbox: Rect {
                x: 10.0,
                y: 0.0,
                w: 16.0 * (Tile::SIZE / 16) as f32-20.0,
                h: 10.0 * (Tile::SIZE / 16) as f32,
            },
            spirte: 0,
            walk_time:get_time(),
        }
    }
    pub fn draw(&mut self, camera_pos: Vec2, tm: &TextureManager, tiles: &Vec<Tile>) {
        self.vel.y += 14.0 * get_frame_time();
        if self.vel.y > 16.0 {
            self.vel.y = 16.0;
        }
        self.pos.y += self.vel.y;
        for i in tiles {
            if i.collide(self.hitbox.x + self.pos.x, self.hitbox.y + self.pos.y, self.hitbox.w, self.hitbox.h) {
                self.pos.y -= self.vel.y;
                self.vel.y = 0.0;
                break;
            }
        }
        if self.vel.y == 0.0 && get_time()-self.walk_time >0.15{
            self.spirte = (self.spirte+1)%2;
            self.img.set_preload(tm.get_preload(format!("assets/crab/walk_{}.png",self.spirte+1).as_str()).unwrap());
            self.walk_time=get_time();
        }

        self.pos.x += self.vel.x;
        let mut turn = self.vel.y == 0.0;
        for i in tiles {
            if i.collide(self.hitbox.x + self.pos.x, self.hitbox.y + self.pos.y, self.hitbox.w, self.hitbox.h) {
                self.pos.x -= self.vel.x;
                self.vel.x *= -1.0;
                turn=false;
                break;
            }
            if turn && ((self.vel.x < 0.0 && i.collide_point(self.pos.x + self.hitbox.x - 1.0, self.pos.y + self.hitbox.y + self.hitbox.h + 10.0))
                    || (self.vel.x > 0.0 && i.collide_point(self.pos.x + self.hitbox.x + self.hitbox.w + 1.0, self.pos.y + self.hitbox.y + self.hitbox.h + 10.0))){
                        turn=false;
            }
        }
        if turn{
            self.vel.x*=-1.0;
        }

        // draw_rectangle(
        //     self.hitbox.x + self.img.get_x(),
        //     self.hitbox.y + self.img.get_y(),
        //     self.hitbox.w,
        //     self.hitbox.h,
        //     Color { r: 1.0, g: 0.0, b: 0.0, a: 0.5 },
        // );
        self.img.set_x(self.pos.x - camera_pos.x);
        self.img.set_y(self.pos.y - camera_pos.y);
        self.img.draw();
    }
}
