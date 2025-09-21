use std::io::{stdout, Write};
use crossterm::{
    cursor::MoveTo,
    style::{Color, Print, SetBackgroundColor, SetForegroundColor, ResetColor},
    QueueableCommand,
};

use crate::game::Game;

impl Game {
    pub fn draw_borders(&self) {
        let mut stdout = stdout();
        // Yellow wall background with star characters
        stdout.queue(SetForegroundColor(Color::Black)).unwrap();
        stdout.queue(SetBackgroundColor(Color::Yellow)).unwrap();

        // Corners (draw as stars)
        stdout.queue(MoveTo(0, 0)).unwrap().queue(Print("*")).unwrap();
        stdout.queue(MoveTo(self.width - 1, 0)).unwrap().queue(Print("*")).unwrap();
        stdout.queue(MoveTo(0, self.height - 1)).unwrap().queue(Print("*")).unwrap();
        stdout.queue(MoveTo(self.width - 1, self.height - 1)).unwrap().queue(Print("*")).unwrap();

        // Top and bottom borders
        for x in 1..self.width - 1 {
            stdout.queue(MoveTo(x, 0)).unwrap().queue(Print("*")).unwrap();
            stdout.queue(MoveTo(x, self.height - 1)).unwrap().queue(Print("*")).unwrap();
        }
        
        // Left and right borders
        for y in 1..self.height - 1 {
            stdout.queue(MoveTo(0, y)).unwrap().queue(Print("*")).unwrap();
            stdout.queue(MoveTo(self.width - 1, y)).unwrap().queue(Print("*")).unwrap();
        }

        stdout.queue(ResetColor).unwrap();
        stdout.flush().unwrap();
    }

    pub fn redraw_borders(&self) {
        let mut stdout = stdout();
        // Yellow wall background with star characters (redraw)
        stdout.queue(SetForegroundColor(Color::Black)).unwrap();
        stdout.queue(SetBackgroundColor(Color::Yellow)).unwrap();
        
        // Redraw corners as stars
        stdout.queue(MoveTo(0, 0)).unwrap().queue(Print("*")).unwrap();
        stdout.queue(MoveTo(self.width - 1, 0)).unwrap().queue(Print("*")).unwrap();
        stdout.queue(MoveTo(0, self.height - 1)).unwrap().queue(Print("*")).unwrap();
        stdout.queue(MoveTo(self.width - 1, self.height - 1)).unwrap().queue(Print("*")).unwrap();
        
        // Redraw top and bottom borders
        for x in 1..self.width - 1 {
            stdout.queue(MoveTo(x, 0)).unwrap().queue(Print("*")).unwrap();
            stdout.queue(MoveTo(x, self.height - 1)).unwrap().queue(Print("*")).unwrap();
        }
        
        // Redraw left and right borders
        for y in 1..self.height - 1 {
            stdout.queue(MoveTo(0, y)).unwrap().queue(Print("*")).unwrap();
            stdout.queue(MoveTo(self.width - 1, y)).unwrap().queue(Print("*")).unwrap();
        }
        
        stdout.queue(ResetColor).unwrap();
        stdout.flush().unwrap();
    }

    pub fn clear_playfield(&self) {
        let mut stdout = stdout();
        // Fill the playfield with a darker gray background for better snake contrast
        stdout.queue(SetBackgroundColor(Color::Rgb { r: 20, g: 20, b: 20 })).unwrap();
        for y in 2..self.height - 1 {
            stdout.queue(MoveTo(1, y)).unwrap();
            let spaces = " ".repeat((self.width - 2) as usize);
            stdout.queue(Print(&spaces)).unwrap();
        }
        stdout.queue(ResetColor).unwrap();
        stdout.flush().unwrap();
    }

    pub fn draw(&self) {
        let mut stdout = stdout();

        self.clear_playfield();

        for (i, &(x, y)) in self.snake.body.iter().enumerate() {
            if x > 0 && y > 1 && x < self.width - 1 && y < self.height - 1 {
                stdout.queue(MoveTo(x, y)).unwrap();
                if i == 0 {
                    stdout.queue(SetForegroundColor(Color::Green)).unwrap();
                    stdout.queue(Print("O")).unwrap();
                } else {
                    stdout.queue(SetForegroundColor(Color::Green)).unwrap();
                    stdout.queue(Print("o")).unwrap();
                }
            }
        }

        if self.food.0 > 0 && self.food.1 > 1 && self.food.0 < self.width - 1 && self.food.1 < self.height - 1 {
            stdout.queue(MoveTo(self.food.0, self.food.1)).unwrap();
            stdout.queue(SetForegroundColor(Color::Red)).unwrap();
            stdout.queue(Print("🍕" )).unwrap();
        }

        let speed_name = match self.speed_level {
            1 => "Slow",
            2 => "Medium", 
            3 => "Fast",
            4 => "Very Fast",
            _ => "Unknown",
        };
        
        let base_hud = format!(" SNAKE | Score: {} | Speed: {} | Music: {} [M/0] | [WASD/Arrows] Move | [Esc] Quit | [R] Restart ", 
            self.score, speed_name, if self.music_enabled { "ON" } else { "OFF" });
        let hud_width = (self.width - 2) as usize;
        let mut hud_info = String::with_capacity(hud_width);
        let mut count = 0usize;
        for ch in base_hud.chars() {
            if count >= hud_width { break; }
            hud_info.push(ch);
            count += 1;
        }
        if count < hud_width {
            hud_info.push_str(&" ".repeat(hud_width - count));
        }
        stdout
            .queue(MoveTo(1, 1)).unwrap()
            .queue(SetBackgroundColor(Color::Black)).unwrap()
            .queue(SetForegroundColor(Color::White)).unwrap()
            .queue(Print(hud_info))
            .unwrap();
        stdout.queue(ResetColor).unwrap();

        self.redraw_borders();
    }

    pub fn draw_game_over_menu(&self) {
        let mut stdout = stdout();
        
        for y in 0..self.height {
            for x in 0..self.width {
                stdout.queue(MoveTo(x, y)).unwrap();
                let color = if y < self.height / 4 {
                    Color::Rgb { r: 120, g: 0, b: 0 }
                } else if y < self.height / 2 {
                    Color::Rgb { r: 220, g: 0, b: 0 }
                } else if y < 3 * self.height / 4 {
                    Color::Rgb { r: 120, g: 0, b: 0 }
                } else {
                    Color::Rgb { r: 60, g: 0, b: 0 }
                };
                stdout.queue(SetBackgroundColor(color)).unwrap();
                stdout.queue(Print(" ")).unwrap();
            }
        }
        
        stdout.queue(SetBackgroundColor(Color::Black)).unwrap();
        
        let title = "GAME OVER";
        let title_x = if self.width > title.len() as u16 { (self.width - title.len() as u16) / 2 } else { 0 };
        let title_y = if self.height > 8 { self.height / 2 - 4 } else { 2 };
        
        stdout.queue(MoveTo(title_x, title_y)).unwrap();
        stdout.queue(SetForegroundColor(Color::White)).unwrap();
        stdout.queue(SetBackgroundColor(Color::Rgb { r: 180, g: 0, b: 0 })).unwrap();
        stdout.queue(Print(title)).unwrap();
        
        let score_text = format!("Final Score: {}", self.score);
        let score_x = if self.width > score_text.len() as u16 { (self.width - score_text.len() as u16) / 2 } else { 0 };
        let score_y = title_y + 2;
        
        stdout.queue(MoveTo(score_x, score_y)).unwrap();
        stdout.queue(SetForegroundColor(Color::White)).unwrap();
        stdout.queue(SetBackgroundColor(Color::Rgb { r: 120, g: 0, b: 0 })).unwrap();
        stdout.queue(Print(&score_text)).unwrap();
        
        let retry_text = "RETRY";
        let exit_text = "EXIT";
        let menu_y = score_y + 3;
        
        let retry_x = if self.width > 25 { (self.width - 25) / 2 } else { 0 };
        stdout.queue(MoveTo(retry_x, menu_y)).unwrap();
        if self.menu_selection == 0 {
            stdout.queue(SetForegroundColor(Color::Black)).unwrap();
            stdout.queue(SetBackgroundColor(Color::Green)).unwrap();
        } else {
            stdout.queue(SetForegroundColor(Color::Green)).unwrap();
            stdout.queue(SetBackgroundColor(Color::DarkRed)).unwrap();
        }
        stdout.queue(Print("  ")).unwrap();
        stdout.queue(Print(retry_text)).unwrap();
        stdout.queue(Print("  ")).unwrap();
        
        let exit_x = retry_x + 15;
        stdout.queue(MoveTo(exit_x, menu_y)).unwrap();
        if self.menu_selection == 1 {
            stdout.queue(SetForegroundColor(Color::Black)).unwrap();
            stdout.queue(SetBackgroundColor(Color::Red)).unwrap();
        } else {
            stdout.queue(SetForegroundColor(Color::Red)).unwrap();
            stdout.queue(SetBackgroundColor(Color::DarkRed)).unwrap();
        }
        stdout.queue(Print("  ")).unwrap();
        stdout.queue(Print(exit_text)).unwrap();
        stdout.queue(Print("  ")).unwrap();
        
        let inst_text = "Use LEFT/RIGHT arrows to navigate, ENTER to select";
        let inst_x = if self.width > inst_text.len() as u16 { (self.width - inst_text.len() as u16) / 2 } else { 0 };
        let inst_y = menu_y + 3;
        
        stdout.queue(MoveTo(inst_x, inst_y)).unwrap();
        stdout.queue(SetForegroundColor(Color::Cyan)).unwrap();
        stdout.queue(SetBackgroundColor(Color::DarkRed)).unwrap();
        stdout.queue(Print(inst_text)).unwrap();
        
        let inst2_text = "ESC to exit game";
        let inst2_x = if self.width > inst2_text.len() as u16 { (self.width - inst2_text.len() as u16) / 2 } else { 0 };
        let inst2_y = inst_y + 1;
        
        stdout.queue(MoveTo(inst2_x, inst2_y)).unwrap();
        stdout.queue(SetForegroundColor(Color::Yellow)).unwrap();
        stdout.queue(SetBackgroundColor(Color::DarkRed)).unwrap();
        stdout.queue(Print(inst2_text)).unwrap();
        
        stdout.queue(ResetColor).unwrap();
        stdout.flush().unwrap();
    }

    pub fn clear_screen(&self) {
        let mut stdout = stdout();
        for y in 0..self.height {
            for x in 0..self.width {
                stdout.queue(MoveTo(x, y)).unwrap();
                stdout.queue(SetBackgroundColor(Color::Black)).unwrap();
                stdout.queue(Print(" ")).unwrap();
            }
        }
        stdout.queue(ResetColor).unwrap();
        stdout.flush().unwrap();
    }
}
