use macroquad::prelude::*;

pub fn draw_background(w: f32, h: f32) {
    clear_background(Color::from_rgba(12, 12, 18, 255));

    draw_circle(
        w * 0.8,
        h * 0.12,
        w * 0.65,
        Color::from_rgba(55, 25, 85, 35),
    );

    draw_circle(
        w * 0.1,
        h * 0.65,
        w * 0.45,
        Color::from_rgba(25, 50, 90, 20),
    );
}

pub fn draw_header(w: f32) {
    draw_text("ANGEL", 20.0, 43.0, 25.0, WHITE);
    draw_text(
        "MUSIC",
        100.0,
        43.0,
        25.0,
        Color::from_rgba(180, 110, 255, 255),
    );

    draw_circle(
        w - 28.0,
        34.0,
        5.0,
        Color::from_rgba(180, 110, 255, 255),
    );
}

pub fn draw_section_title(title: &str, y: f32) {
    draw_text(
        title,
        22.0,
        y,
        19.0,
        Color::from_rgba(190, 185, 205, 255),
    );
}

pub fn draw_cover(w: f32, h: f32) {
    let size = (w - 64.0).min(h * 0.34);
    let x = (w - size) * 0.5;
    let y = h * 0.12;

    draw_rectangle(
        x,
        y,
        size,
        size,
        Color::from_rgba(35, 25, 60, 255),
    );

    draw_circle(
        w * 0.5,
        y + size * 0.5,
        size * 0.36,
        Color::from_rgba(100, 50, 160, 255),
    );

    draw_circle(
        w * 0.5,
        y + size * 0.5,
        size * 0.25,
        Color::from_rgba(30, 20, 50, 255),
    );

    draw_circle(
        w * 0.5,
        y + size * 0.5,
        size * 0.08,
        Color::from_rgba(190, 130, 255, 255),
    );

    draw_line(
        x + size * 0.1,
        y + size * 0.8,
        x + size * 0.9,
        y + size * 0.2,
        3.0,
        Color::from_rgba(210, 170, 255, 180),
    );

    draw_text(
        "A",
        w * 0.5 - 17.0,
        y + size * 0.5 + 9.0,
        28.0,
        WHITE,
    );
}

pub fn draw_progress(w: f32, h: f32, duration: &str) {
    let x = 22.0;
    let y = h * 0.61;
    let width = w - 44.0;

    draw_rectangle(
        x,
        y,
        width,
        4.0,
        Color::from_rgba(65, 60, 75, 255),
    );

    draw_rectangle(
        x,
        y,
        width * 0.28,
        4.0,
        Color::from_rgba(190, 120, 255, 255),
    );

    draw_circle(x + width * 0.28, y + 2.0, 6.0, WHITE);

    draw_text("00:00", x, y + 25.0, 12.0, GRAY);
    draw_text(duration, w - 58.0, y + 25.0, 12.0, GRAY);
}

pub fn draw_controls(w: f32, h: f32, playing: bool) {
    let cy = h * 0.77;

    draw_circle(
        w * 0.5,
        cy,
        32.0,
        Color::from_rgba(175, 105, 255, 255),
    );

    if playing {
        draw_rectangle(w * 0.5 - 10.0, cy - 11.0, 7.0, 22.0, WHITE);
        draw_rectangle(w * 0.5 + 3.0, cy - 11.0, 7.0, 22.0, WHITE);
    } else {
        draw_triangle(
            vec2(w * 0.5 - 7.0, cy - 13.0),
            vec2(w * 0.5 - 7.0, cy + 13.0),
            vec2(w * 0.5 + 15.0, cy),
            WHITE,
        );
    }

    draw_triangle(
        vec2(w * 0.27 + 8.0, cy - 12.0),
        vec2(w * 0.27 + 8.0, cy + 12.0),
        vec2(w * 0.27 - 8.0, cy),
        LIGHTGRAY,
    );

    draw_rectangle(w * 0.27 - 12.0, cy - 12.0, 3.0, 24.0, LIGHTGRAY);

    draw_triangle(
        vec2(w * 0.73 - 8.0, cy - 12.0),
        vec2(w * 0.73 - 8.0, cy + 12.0),
        vec2(w * 0.73 + 8.0, cy),
        LIGHTGRAY,
    );

    draw_rectangle(w * 0.73 + 9.0, cy - 12.0, 3.0, 24.0, LIGHTGRAY);
}

pub fn draw_navigation(w: f32, h: f32, active: usize) {
    let y = h - 72.0;

    draw_rectangle(
        0.0,
        y,
        w,
        72.0,
        Color::from_rgba(19, 18, 27, 255),
    );

    let labels = [
        ("HOME", 0),
        ("LIBRARY", 1),
        ("FAVORITES", 2),
    ];

    for (label, index) in labels {
        let x = w * (index as f32 + 0.5) / 3.0;

        let color = if active == index {
            Color::from_rgba(190, 125, 255, 255)
        } else {
            GRAY
        };

        draw_circle(x, y + 23.0, 4.0, color);

        let text_size = 12.0;
        let text_width = measure_text(label, None, text_size as u16, 1.0).width;

        draw_text(
            label,
            x - text_width * 0.5,
            y + 49.0,
            text_size,
            color,
        );
    }
}

pub fn draw_demo_label(_w: f32, h: f32) {
    draw_text(
        "UI PREVIEW - AUDIO ENGINE COMING NEXT",
        12.0,
        h - 82.0,
        10.0,
        Color::from_rgba(130, 120, 150, 255),
    );
}

