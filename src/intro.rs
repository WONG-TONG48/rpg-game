use macroquad::prelude::*;
use crate::ui::still_image::StillImage;
use crate::utils::preload_image::TextureManager;



pub async fn run(tm:&TextureManager) -> String {
    let frames:[(&str,f64);10] = [
    ("assets/intro/frame_1.png",1.0),
    ("assets/intro/frame_2.png",1.0),
    ("assets/intro/frame_3.png",1.0),
    ("assets/intro/frame_4.png",1.5),
    ("assets/intro/frame_5.png",1.0),
    ("assets/intro/frame_6.png",1.5),
    ("assets/intro/frame_7.png",1.0),
    ("assets/intro/frame_8.png",0.75),
    ("assets/intro/frame_9.png",0.75),
    ("assets/intro/frame_10.png",6.0),
];
    let mut last_change = get_time();
    let mut img = StillImage::from_preload(tm.get_preload(frames[0].0).unwrap(), screen_width(), screen_height(), 0.0, 0.0, true, 1.0);
    let mut frame:usize = 0;
    loop {
        clear_background(BLUE);
        if get_time()-last_change>frames[frame].1{
            if frame==frames.len()-1{
                return "level1".to_string();
            }
            frame+=1;
            last_change=get_time();
            img.set_preload(tm.get_preload(frames[frame].0).unwrap());
        }
        img.draw();
        next_frame().await;
    }
}