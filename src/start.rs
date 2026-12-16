use macroquad::prelude::*;
use crate::ui::still_image::StillImage;

use crate::utils::preload_image::TextureManager;
use crate::ui::text_input::TextInput;
    use crate::ui::label::Label;
    use crate::ui::text_button::TextButton;



pub async fn run(tm:&TextureManager) -> String {
    let bg_img = StillImage::from_preload(tm.get_preload("assets/start_screen.png").unwrap(), screen_width(), screen_height(), 0.0, 0.0, true, 1.0);
        let title_img = StillImage::from_preload(tm.get_preload("assets/title.png").unwrap(), 1400.0, 1000.0, 300.0, 50.0, true, 1.0);
    let mut user_input = TextInput::new(1700.0, 150.0, 300.0, 80.0, 50.0);
    let mut pass_input = TextInput::new(1700.0, 350.0, 300.0, 80.0, 50.0);

    let user_out = Label::new("Username:", 1700.0, 100.0, 30);

     let pass_out = Label::new("Password:", 1700.0, 300.0, 30);

     let login_text = TextButton::new(
        1700.0,
        500.0,
        200.0,
        60.0,
        "Login",
        BLUE,
        GREEN,
        30
    );

    let signup_text = TextButton::new(
        1950.0,
        500.0,
        200.0,
        60.0,
        "Sign Up",
        BLUE,
        GREEN,
        30
    );
 
    loop {
        clear_background(BLUE);
        bg_img.draw();
        title_img.draw();
        user_input.draw();
        user_out.draw();
        pass_input.draw();
        pass_out.draw();
        if login_text.click() {
            return "level1".to_string();
        }
        if signup_text.click() {
            return "editor".to_string();
        }
        
        next_frame().await;
    }
}