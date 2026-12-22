
use macroquad::prelude::*;

use crate::library::{self, Track};
use crate::ui;

pub struct App {
    pub tracks: Vec<Track>,
    pub current_track: usize,
    pub playing: bool,
    pub favorite: bool,
    pub active_tab: usize,
}

impl App {
    pub fn new() -> Self {
        Self {
            tracks: library::tracks(),
            current_track: 0,
            playing: false,
            favorite: false,
            active_tab: 0,
        }
    }

    pub fn update(&mut self, _dt: f32) {
        let w = screen_width();
        let h = screen_height();

        let (x, y) = mouse_position();

        if !is_mouse_button_pressed(MouseButton::Left) {
            return;
        }

        let nav_y = h - 72.0;

        if y >= nav_y {
            if x < w / 3.0 {
                self.active_tab = 0;
            } else if x < w * 2.0 / 3.0 {
                self.active_tab = 1;
            } else {
                self.active_tab = 2;
            }
            return;
        }

        if self.active_tab == 0 {
            if y > h * 0.43 && y < h * 0.53 && x > w - 85.0 {
                self.favorite = !self.favorite;
                return;
            }

            if y > h * 0.72 && y < h * 0.84 {
                if x < w * 0.35 {
                    self.previous_track();
                } else if x <= w * 0.65 {
                    self.playing = !self.playing;
                } else {
                    self.next_track();
                }
                return;
            }
        }

        if self.active_tab == 1 {
            for i in 0..self.tracks.len() {
                let row_y = 175.0 + i as f32 * 67.0;

                if y >= row_y && y < row_y + 57.0 {
                    self.current_track = i;
                    self.playing = true;
                    return;
                }
            }
        }
    }

    pub fn next_track(&mut self) {
        if self.tracks.is_empty() {
            return;
        }

        self.current_track =
            (self.current_track + 1) % self.tracks.len();

        self.playing = true;
    }

    pub fn previous_track(&mut self) {
        if self.tracks.is_empty() {
            return;
        }

        if self.current_track == 0 {
            self.current_track = self.tracks.len() - 1;
        } else {
            self.current_track -= 1;
        }

        self.playing = true;
    }

    pub fn draw(&self) {
        clear_background(Color::from_rgba(12, 12, 18, 255));

        let w = screen_width();
        let h = screen_height();

        ui::draw_background(w, h);
        ui::draw_header(w);

        match self.active_tab {
            0 => self.draw_home(w, h),
            1 => self.draw_library(w, h),
            _ => self.draw_favorites(w, h),
        }

        ui::draw_navigation(w, h, self.active_tab);
        ui::draw_demo_label(w, h);
    }

    fn draw_home(&self, w: f32, h: f32) {
        let Some(track) = self.tracks.get(self.current_track) else {
            return;
        };

        ui::draw_section_title("NOW PLAYING", 90.0);
        ui::draw_cover(w, h);

        draw_text(track.title, 28.0, h * 0.46, 29.0, WHITE);
        draw_text(track.artist, 16.0, h * 0.46 + 30.0, 16.0, GRAY);

        let heart = if self.favorite { "♥" } else { "♡" };

        draw_text(
            heart,
            w - 54.0,
            h * 0.46 + 12.0,
            34.0,
            Color::from_rgba(255, 90, 130, 255),
        );

        ui::draw_progress(w, h, track.duration);
        ui::draw_controls(w, h, self.playing);

        draw_text("UP NEXT", 22.0, h * 0.88, 18.0, WHITE);

        if !self.tracks.is_empty() {
            let next = (self.current_track + 1) % self.tracks.len();

            draw_text(
                self.tracks[next].title,
                22.0,
                h * 0.88 + 25.0,
                15.0,
                LIGHTGRAY,
            );
        }
    }

    fn draw_library(&self, w: f32, h: f32) {
        ui::draw_section_title("YOUR LIBRARY", 100.0);
        draw_text("DEMO TRACKS", 22.0, 145.0, 15.0, GRAY);

        for (i, track) in self.tracks.iter().enumerate() {
            let y = 175.0 + i as f32 * 67.0;

            if y > h - 100.0 {
                break;
            }

            let selected = i == self.current_track;

            let bg = if selected {
                Color::from_rgba(55, 45, 80, 255)
            } else {
                Color::from_rgba(27, 27, 36, 255)
            };

            draw_rectangle(16.0, y, w - 32.0, 57.0, bg);

            draw_text(&format!("{:02}", i + 1), 28.0, y + 34.0, 16.0, GRAY);
            draw_text(track.title, 68.0, y + 25.0, 17.0, WHITE);
            draw_text(track.artist, 68.0, y + 44.0, 12.0, GRAY);
            draw_text(track.duration, w - 75.0, y + 34.0, 13.0, LIGHTGRAY);
        }
    }

    fn draw_favorites(&self, w: f32, _h: f32) {
        ui::draw_section_title("FAVORITES", 100.0);

        if !self.favorite {
            draw_text("No favorite tracks yet", 22.0, 190.0, 18.0, GRAY);
            draw_text("Tap the heart on Now Playing", 22.0, 220.0, 14.0, DARKGRAY);
        } else if let Some(track) = self.tracks.get(self.current_track) {
            draw_rectangle(
                16.0,
                155.0,
                w - 32.0,
                65.0,
                Color::from_rgba(35, 30, 48, 255),
            );

            draw_text(track.title, 30.0, 185.0, 19.0, WHITE);
            draw_text(track.artist, 30.0, 205.0, 13.0, GRAY);
        }
    }
}
