use crate::game::tile::Tile;
use crate::ui::still_image::StillImage;
use crate::utils::preload_image::TextureManager;
use macroquad::prelude::*;

pub struct Slime {
    img: StillImage,
    vel: Vec2,
    pub pos: Vec2,
    hitbox: Rect,
    spirte: u8,
    max_hp: f32,
    hp: f32,
}
impl Slime {
    pub fn new(pos: Vec2, tm: &TextureManager) -> Slime {
        Slime {
            img: StillImage::from_preload(tm.get_preload("assets/slime/normal.png").unwrap(), Tile::SIZE as f32, Tile::SIZE as f32, 0.0, 0.0, true, 1.0),
            vel: Vec2::new(-1.0, 0.0),
            pos,
            hitbox: Rect {
                x: 0.0,
                y: 32.0,
                w: 16.0 * (Tile::SIZE / 16) as f32,
                h: 11.0 * (Tile::SIZE / 16) as f32,
            },
            spirte: 0,
            max_hp: 10.0,
            hp: 10.0,
        }
    }
    pub fn draw(&mut self, camera_pos: Vec2, tm: &TextureManager, tiles: &Vec<Tile>) {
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
                if self.vel.y < 0.0 {
                    self.vel.y *= -0.2;
                } else {
                    self.vel.y = -10.0;
                }
                break;
            }
        }
        if self.vel.y < -2.0 {
            if self.spirte != 1 {
                self.img.set_preload(tm.get_preload("assets/slime/squish.png").unwrap());
                self.spirte = 1;
            }
        } else if self.vel.y > 2.0 {
            if self.spirte != 2 {
                self.img.set_preload(tm.get_preload("assets/slime/stretch.png").unwrap());
                self.spirte = 2;
            }
        } else {
            if self.spirte != 0 {
                self.img.set_preload(tm.get_preload("assets/slime/normal.png").unwrap());
                self.spirte = 0;
            }
        }

        self.pos.x += self.vel.x;
        for i in tiles {
            if i.collide(self.hitbox.x + self.pos.x, self.hitbox.y + self.pos.y, self.hitbox.w, self.hitbox.h) {
                self.pos.x -= self.vel.x;
                self.vel.x *= -1.0;
                break;
            }
        }
        // draw_rectangle(self.hitbox.x+self.img.get_x(), self.hitbox.y+self.img.get_y(), self.hitbox.w,self.hitbox.h, Color { r: 1.0, g: 0.0, b: 0.0, a: 0.5 });
        self.img.set_x(self.pos.x - camera_pos.x);
        self.img.set_y(self.pos.y - camera_pos.y);
        self.img.draw();
        if self.max_hp != self.hp {
            draw_rectangle(self.img.get_x() + 13.0, self.img.get_y() - 2.0, 104.0, 14.0, BLACK);
            draw_rectangle(self.img.get_x() + 15.0, self.img.get_y() + 0.0, 100.0, 10.0, RED);
            draw_rectangle(self.img.get_x() + 15.0, self.img.get_y() + 0.0, 100.0 * (self.hp / self.max_hp), 10.0, GREEN);
        }
    }
}
