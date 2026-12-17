use crate::game::tile::Tile;
use crate::ui::still_image::StillImage;
use crate::utils::preload_image::TextureManager;
use macroquad::prelude::*;

pub struct Player {
    img: StillImage,
    vel: Vec2,
    speed: f32,
    pos: Vec2,
    hitbox: Rect,
    sprite: u8,
    walk_time: f64,
    flipped: bool,
    coyote_frames:i32,
    max_hp:f32,
    hp:f32,
    i_time:f32,
    attack_time:f64,
}
const SPRITES: [&str; 16] = [
    "assets/player/idle.png",
    "assets/player/walk1.png",
    "assets/player/walk2.png",
    "assets/player/walk3.png",
    "assets/player/walk2.png",
    "assets/player/fall.png",
    "assets/player/jump.png",
    "assets/player/attack.png",
    "assets/player/idlef.png",
    "assets/player/walk1f.png",
    "assets/player/walk2f.png",
    
    "assets/player/walk3f.png",
    "assets/player/walk2f.png",

    "assets/player/fallf.png",
    "assets/player/jumpf.png",
    "assets/player/attackf.png",
];
impl Player {
    pub fn new(pos: Vec2,max_hp:f32, tm: &TextureManager) -> Player {
        Player {
            img: StillImage::from_preload(tm.get_preload("assets/player/idle.png").unwrap(), Tile::SIZE as f32 * 1.5, Tile::SIZE as f32 * 3.0, 0.0, 0.0, true, 1.0),
            vel: Vec2::new(0.0, 0.0),
            pos,
            hitbox: Rect { x: 60.0, y: 90.0, w: 80.0, h: 290.0 },
            sprite: 0,
            walk_time: get_time(),
            speed: 10.0,
            flipped: false,
            coyote_frames:0,
            max_hp,
            hp:max_hp,
            i_time:0.0,
            attack_time:get_time(),
        }
    }
    pub fn get_pos(&self)->Vec2{
        self.pos + self.img.size()/2.0
    }
    fn set_sprite(&mut self, sprite: u8, tm: &TextureManager) {
        if self.sprite == sprite + if self.flipped { 8 } else { 0 } {
            return;
        }
        self.walk_time = get_time();
        self.sprite = sprite + if self.flipped { 8 } else { 0 };
        self.img.set_preload(tm.get_preload(SPRITES[self.sprite as usize]).unwrap());
    }
    pub fn take_damage(&mut self,dmg:f32){
        self.hp-=dmg;
        self.i_time=3.0;
    }
    pub fn is_attacking(&self)->bool{
        self.sprite==7||self.sprite==15
    }
    pub fn draw(&mut self, camera_pos: Vec2, tm: &TextureManager, tiles: &Vec<Tile>) {
        self.vel.x += self.vel.x * -2.0 * get_frame_time();
        self.vel.y += 14.0 * get_frame_time();
        if self.vel.y > 16.0 {
            self.vel.y = 16.0;
        }
        if is_key_down(KeyCode::Space) && self.coyote_frames <10{
            self.vel.y -= 1.0;
        }
        if is_mouse_button_pressed(MouseButton::Left){
            self.set_sprite(7, tm);
            self.walk_time+=0.1;
        }

        self.pos.y += self.vel.y;
        self.coyote_frames+=1;
        for i in tiles {
            if i.collide(self.hitbox.x + self.pos.x, self.hitbox.y + self.pos.y, self.hitbox.w, self.hitbox.h) {
                self.pos.y -= self.vel.y;
                if self.vel.y >0.0{
                self.coyote_frames = 0;
                }
                self.vel.y = 0.0;
                
                break;
            }
        }

        let x_input = (is_key_down(KeyCode::D) || is_key_down(KeyCode::Right)) as i8 - (is_key_down(KeyCode::A) || is_key_down(KeyCode::Left)) as i8;
        if x_input == -1 {
            self.flipped = true;
        } else if x_input == 1 {
            self.flipped = false;
        }
        self.vel.x += x_input as f32 * self.speed * get_frame_time();
        self.vel.x = self.vel.x.clamp(-5.0, 5.0);

        if self.vel.y > 0.0 {
            if get_time() - self.walk_time > 0.1 {
                self.set_sprite(5, tm);
            }
        } else if self.vel.y < 0.0 {
            if get_time() - self.walk_time > 0.1 {
                self.set_sprite(6, tm);
            }
        } else if x_input != 0 {
            if get_time() - self.walk_time > 0.2 {
                self.set_sprite((self.sprite) % 4 + 1, tm);
            }
        } else {
            if get_time() - self.walk_time > 0.1 {
                self.set_sprite(0, tm);
            }if camera_pos.x -1000.0> self.pos.x + self.img.size().x
            || self.pos.x > camera_pos.x + screen_width()+1000.0
            || camera_pos.y - 1000.0> self.pos.y + self.img.size().y
            || self.pos.y > camera_pos.y + screen_height() + 1000.0
        {
            return;
        }
        }
        self.pos.x += self.vel.x;
        for i in tiles {
            if i.collide(self.hitbox.x + self.pos.x, self.hitbox.y + self.pos.y, self.hitbox.w, self.hitbox.h) {
                self.pos.x -= self.vel.x;
                self.vel.x *= -0.1;
                break;
            }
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
        draw_rectangle(self.img.get_x()+25.0, self.img.get_y()+35.0, 160.0, 30.0, BLACK);
        draw_rectangle(self.img.get_x()+30.0, self.img.get_y()+40.0, 150.0, 20.0,RED);
        draw_rectangle(self.img.get_x()+30.0, self.img.get_y()+40.0, 150.0*(self.hp/self.max_hp), 20.0,GREEN);
        if self.i_time>0.0{
            self.i_time-=get_frame_time();
            if (self.i_time*4.0) as i32%2 ==0{
                self.img.draw();
            }
        }else{
        self.img.draw();
        }
    }
}
