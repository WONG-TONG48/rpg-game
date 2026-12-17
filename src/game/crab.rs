use crate::game::tile::Tile;
use crate::ui::still_image::StillImage;
use crate::utils::preload_image::TextureManager;
use macroquad::prelude::*;
use crate::game::player::Player;


pub struct Crab {
    img: StillImage,
    vel: Vec2,
    pub pos: Vec2,
    hitbox: Rect,
    spirte: u8,
    walk_time: f64,
    max_hp: f32,
    hp: f32,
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
                w: 16.0 * (Tile::SIZE / 16) as f32 - 20.0,
                h: 10.0 * (Tile::SIZE / 16) as f32,
            },
            spirte: 0,
            walk_time: get_time(),
            max_hp: 10.0,
            hp: 10.0,
        }
    }
    pub fn draw(&mut self, camera_pos: Vec2, tm: &TextureManager, tiles: &Vec<Tile>, player:&mut Player) {
        if camera_pos.x - 1000.0 > self.pos.x + self.img.size().x
            || self.pos.x > camera_pos.x + screen_width() + 1000.0
            || camera_pos.y - 1000.0 > self.pos.y + self.img.size().y
            || self.pos.y > camera_pos.y + screen_height() + 1000.0
        {
            return;
        }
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
        if self.vel.y == 0.0 && get_time() - self.walk_time > 0.15 {
            self.spirte = (self.spirte + 1) % 2;
            self.img.set_preload(tm.get_preload(format!("assets/crab/walk_{}.png", self.spirte + 1).as_str()).unwrap());
            self.walk_time = get_time();
        }
        let mid_pos = self.pos+self.img.size()/2.0;
        if self.vel.y==0.0 && player.get_pos().distance(mid_pos)<250.0 && (player.get_pos().x - mid_pos.x).signum() == self.vel.x.signum(){
            self.vel.y=-12.0
        }
        self.pos.x += self.vel.x;
        let mut turn = self.vel.y == 0.0;
        for i in tiles {
            if i.collide(self.hitbox.x + self.pos.x, self.hitbox.y + self.pos.y, self.hitbox.w, self.hitbox.h) {
                self.pos.x -= self.vel.x;
                self.vel.x *= -1.0;
                turn = false;
                break;
            }
            if turn
                && ((self.vel.x < 0.0 && i.collide_point(self.pos.x + self.hitbox.x - 1.0, self.pos.y + self.hitbox.y + self.hitbox.h + 15.0))
                    || (self.vel.x > 0.0 && i.collide_point(self.pos.x + self.hitbox.x + self.hitbox.w + 1.0, self.pos.y + self.hitbox.y + self.hitbox.h + 15.0)))
            {
                turn = false;
            }
        }
        if turn {
            self.vel.x *= -1.0;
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
        if self.hp != self.max_hp {
            draw_rectangle(self.img.get_x() + 13.0, self.img.get_y() - 17.0, 104.0, 14.0, BLACK);
            draw_rectangle(self.img.get_x() + 15.0, self.img.get_y() - 15.0, 100.0, 10.0, RED);
            draw_rectangle(self.img.get_x() + 15.0, self.img.get_y() - 15.0, 100.0 * (self.hp / self.max_hp), 10.0, GREEN);
        }
    }
}
