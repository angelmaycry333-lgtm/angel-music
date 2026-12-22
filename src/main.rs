
mod app;
mod ui;
mod library;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "ANGEL MUSIC".to_string(),
        window_width: 430,
        window_height: 850,
        high_dpi: true,
        fullscreen: false,
        sample_count: 1,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = app::App::new();

    loop {
        let dt = get_frame_time().min(0.05);
        app.update(dt);
        app.draw();
        next_frame().await;
    }
}
