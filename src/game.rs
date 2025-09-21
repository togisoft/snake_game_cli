use std::time::Duration;
use std::thread;
use rand::Rng;
use crossterm::event::{KeyCode, KeyEvent};

use crate::audio::AudioSystem;

#[derive(Clone)]
pub struct Snake {
    pub body: Vec<(u16, u16)>,
    pub direction: (i16, i16),
}

pub struct Game {
    pub snake: Snake,
    pub food: (u16, u16),
    pub score: u32,
    pub game_over: bool,
    pub width: u16,
    pub height: u16,
    pub audio: AudioSystem,
    pub emoji_mode: bool,
    pub music_enabled: bool,
    pub speed_level: u32,
    pub game_over_menu: bool,
    pub menu_selection: u32,
}

impl Game {
    pub fn new(width: u16, height: u16, speed_level: u32) -> Self {
        let width = width.max(15);
        let height = height.max(15);

        let safe_start_x = (width / 2).max(3);
        let safe_start_y = (height / 2).max(8);
        
        let mut game = Game {
            snake: Snake {
                body: vec![
                    (safe_start_x, safe_start_y), 
                    (safe_start_x - 1, safe_start_y), 
                    (safe_start_x - 2, safe_start_y)
                ],
                direction: (1, 0),
            },
            food: (5, 5),
            score: 0,
            game_over: false,
            width,
            height,
            audio: AudioSystem::new(),
            emoji_mode: false,
            music_enabled: true,
            speed_level,
            game_over_menu: false,
            menu_selection: 0,
        };

        game.food = game.random_free_cell();
        game
    }

    pub fn update(&mut self) {
        let head = self.snake.body[0];
        let new_x = (head.0 as i16) + self.snake.direction.0;
        let new_y = (head.1 as i16) + self.snake.direction.1;

        if new_x < 0 || new_y < 0 {
            self.end_game();
            return;
        }

        let new_head = (new_x as u16, new_y as u16);

        if new_head.0 <= 0 || new_head.1 <= 1 ||
            new_head.0 >= self.width - 1 || new_head.1 >= self.height - 1 {
            self.end_game();
            return;
        }
        if self.snake.body.contains(&new_head) {
            self.end_game();
            return;
        }

        self.snake.body.insert(0, new_head);

        if new_head == self.food {
            self.score = self.score.saturating_add(1);
            self.food = self.random_free_cell();
            self.audio.play_mp3("eat.mp3");
        } else {
            self.snake.body.pop();
        }
    }

    pub fn random_free_cell(&self) -> (u16, u16) {
        let mut rng = rand::rng();
        let xmin = 1;
        let ymin = 2;
        let xmax = self.width - 2;
        let ymax = self.height - 2;

        if xmax <= xmin || ymax <= ymin {
            return (xmin, ymin);
        }

        loop {
            let x = rng.random_range(xmin..=xmax);
            let y = rng.random_range(ymin..=ymax);
            let pos = (x, y);

            if !self.snake.body.contains(&pos) {
                return pos;
            }
        }
    }

    pub fn end_game(&mut self) {
        self.game_over = true;
        self.game_over_menu = true;
        self.menu_selection = 0;
        
        self.audio.stop_background_music();
        self.audio.play_mp3("gameover.mp3");
        self.audio.multi_beep(3);
    }

    pub fn wait_for_game_over_sound(&self) {
        let mut wait_time = 0;
        while self.audio.is_game_over_playing() && wait_time < 50 {
            thread::sleep(Duration::from_millis(100));
            wait_time += 1;
        }
        thread::sleep(Duration::from_millis(500));
    }

    pub fn get_speed_delay(&self) -> u64 {
        let base_delay = match self.speed_level {
            1 => 120,
            2 => 80,
            3 => 50,
            4 => 30,
            _ => 80,
        };
        
        let min_delay = match self.speed_level {
            1 => 50,
            2 => 30,
            3 => 20,
            4 => 15,
            _ => 30,
        };
        
        let speed_increase = (self.score * 8).min(100) as u64;
        if base_delay > speed_increase {
            (base_delay - speed_increase).max(min_delay)
        } else {
            min_delay
        }
    }

    pub fn handle_menu_input(&mut self, key_event: &KeyEvent) -> bool {
        match key_event.code {
            KeyCode::Left => {
                self.menu_selection = 0;
                self.audio.beep();
            },
            KeyCode::Right => {
                self.menu_selection = 1;
                self.audio.beep();
            },
            KeyCode::Enter => {
                if self.menu_selection == 0 {
                    // Retry - reset game and redraw
                    self.clear_screen();
                    self.game_over = false;
                    self.game_over_menu = false;
                    self.score = 0;
                    self.snake = Snake {
                        body: vec![
                            ((self.width / 2).max(3), (self.height / 2).max(8)),
                            ((self.width / 2).max(3) - 1, (self.height / 2).max(8)),
                            ((self.width / 2).max(3) - 2, (self.height / 2).max(8))
                        ],
                        direction: (1, 0),
                    };
                    self.food = self.random_free_cell();
                    if self.music_enabled {
                        self.audio.start_background_music();
                    }
                    self.draw_borders();
                    self.draw();
                    return true;
                } else {
                    // Exit
                    return false;
                }
            },
            KeyCode::Esc => {
                // Exit game
                return false;
            },
            _ => {}
        }
        true
    }
}
