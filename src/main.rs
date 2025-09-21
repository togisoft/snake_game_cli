use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType, size, EnterAlternateScreen, LeaveAlternateScreen},
    cursor::{Hide, Show, MoveTo},
    style::Print,
    QueueableCommand,
};
use std::{io::stdout, time::Duration, thread};
use std::io::Write;
#[cfg(target_os = "windows")]
use std::process::Command;
use crossterm::style::{Color, SetBackgroundColor, SetForegroundColor, ResetColor};

mod audio;
mod game;
mod render;
use crate::game::Game;




fn select_terminal_size() -> (u16, u16) {
    use std::io::{self, Write};
    
    println!("\nSNAKE ARCADE - Terminal Setup");
    println!("Select your preferred terminal size:");
    println!("1. Small (40x20) - Compact");
    println!("2. Medium (60x25) - Standard");
    println!("3. Large (80x30) - Spacious");
    println!("4. Extra Large (100x35) - Maximum");
    println!("5. Auto-detect current terminal size");
    print!("\nEnter your choice (1-5): ");
    
    io::stdout().flush().unwrap();
    
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    
    match input.trim().parse::<u32>() {
        Ok(1) => (40, 20),
        Ok(2) => (60, 25),
        Ok(3) => (80, 30),
        Ok(4) => (100, 35),
        Ok(5) => {
            let (w, h) = size().unwrap();
            (w, h)
        },
        _ => {
            println!("Invalid choice! Using Medium size (60x25).");
            (60, 25)
        }
    }
}

fn show_arcade_start_menu(width: u16, height: u16) -> u32 {
    // Enable raw mode for keyboard input
    enable_raw_mode().unwrap();
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen, Hide).unwrap();
    
    // Use provided width and height
    let mut selection = 0u32;
    let options = [
        "Slow (Easy) - 120ms",
        "Medium (Normal) - 80ms", 
        "Fast (Hard) - 50ms",
        "Very Fast (Expert) - 30ms"
    ];
    
    loop {
        
        // Create arcade-style background
        for y in 0..height {
            for x in 0..width {
                stdout.queue(MoveTo(x, y)).unwrap();
                let color = if y < height / 4 {
                    Color::Rgb { r: 0, g: 32, b: 96 }
                } else if y < height / 2 {
                    Color::Rgb { r: 0, g: 64, b: 160 }
                } else if y < 3 * height / 4 {
                    Color::Rgb { r: 0, g: 32, b: 96 }
                } else {
                    Color::Rgb { r: 0, g: 16, b: 48 }
                };
                stdout.queue(SetBackgroundColor(color)).unwrap();
                stdout.queue(Print(" ")).unwrap();
            }
        }
        
        // Arcade title
        let title = "SNAKE ARCADE";
        let title_x = if width > title.len() as u16 {
            (width - title.len() as u16) / 2
        } else {
            0
        };
        let title_y = height / 2 - 6;
        
        stdout.queue(MoveTo(title_x, title_y)).unwrap();
        stdout.queue(SetForegroundColor(Color::Yellow)).unwrap();
        stdout.queue(SetBackgroundColor(Color::Rgb { r: 0, g: 32, b: 96 })).unwrap();
        stdout.queue(Print(title)).unwrap();
        
        // Subtitle
        let subtitle = "Classic Snake Game";
        let subtitle_x = if width > subtitle.len() as u16 {
            (width - subtitle.len() as u16) / 2
        } else {
            0
        };
        let subtitle_y = title_y + 2;
        
        stdout.queue(MoveTo(subtitle_x, subtitle_y)).unwrap();
        stdout.queue(SetForegroundColor(Color::Cyan)).unwrap();
        stdout.queue(SetBackgroundColor(Color::Rgb { r: 0, g: 32, b: 96 })).unwrap();
        stdout.queue(Print(subtitle)).unwrap();
        
        // Speed selection
        let speed_text = "Select Game Speed:";
        let speed_x = if width > speed_text.len() as u16 {
            (width - speed_text.len() as u16) / 2
        } else {
            0
        };
        let speed_y = subtitle_y + 3;
        
        stdout.queue(MoveTo(speed_x, speed_y)).unwrap();
        stdout.queue(SetForegroundColor(Color::White)).unwrap();
        stdout.queue(SetBackgroundColor(Color::Rgb { r: 0, g: 32, b: 96 })).unwrap();
        stdout.queue(Print(speed_text)).unwrap();
        
        // Speed options with selection highlighting
        for (i, option) in options.iter().enumerate() {
            let option_x = if width > option.len() as u16 {
                (width - option.len() as u16) / 2
            } else {
                0
            };
            let option_y = speed_y + 2 + i as u16;
            
            stdout.queue(MoveTo(option_x, option_y)).unwrap();
            
            if i == selection as usize {
                // Selected option - highlighted
                stdout.queue(SetForegroundColor(Color::Black)).unwrap();
                stdout.queue(SetBackgroundColor(Color::Rgb { r: 0, g: 200, b: 0 })).unwrap();
            } else {
                // Unselected option
                stdout.queue(SetForegroundColor(Color::White)).unwrap();
                stdout.queue(SetBackgroundColor(Color::Rgb { r: 0, g: 32, b: 96 })).unwrap();
            }

            stdout.queue(Print(option)).unwrap();
        }

        // Instructions
        let inst_text = "Use UP/DOWN arrows to navigate, ENTER to select";
        let inst_x = if width > inst_text.len() as u16 {
            (width - inst_text.len() as u16) / 2
        } else {
            0
        };
        let inst_y = speed_y + 7;

        stdout.queue(MoveTo(inst_x, inst_y)).unwrap();
        stdout.queue(SetForegroundColor(Color::Yellow)).unwrap();
        stdout.queue(SetBackgroundColor(Color::Rgb { r: 0, g: 32, b: 96 })).unwrap();
        stdout.queue(Print(inst_text)).unwrap();

        stdout.queue(ResetColor).unwrap();
        stdout.flush().unwrap();

        // Handle keyboard input
        if event::poll(Duration::from_millis(100)).unwrap() {
            match event::read().unwrap() {
                Event::Key(key_event) => {
                    match key_event.code {
                        KeyCode::Up => {
                            if selection > 0 {
                                selection -= 1;
                            } else {
                                selection = options.len() as u32 - 1;
                            }
                        },
                        KeyCode::Down => {
                            selection = (selection + 1) % options.len() as u32;
                        },
                        KeyCode::Enter => {
                            // Exit raw mode and return selection
                            stdout.queue(ResetColor).unwrap();
                            execute!(stdout, Show, LeaveAlternateScreen).unwrap();
                            disable_raw_mode().unwrap();
                            return selection + 1; // Return 1-4 instead of 0-3
                        },
                        KeyCode::Esc => {
                            // Exit with default selection
                            stdout.queue(ResetColor).unwrap();
                            execute!(stdout, Show, LeaveAlternateScreen).unwrap();
                            disable_raw_mode().unwrap();
                            return 2; // Default to Medium
                        },
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }
}

fn init_console_utf8() {
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("cmd")
            .args(["/C", "chcp 65001 > nul"])
            .status();
    }
}

fn main() {
    init_console_utf8();
    let (width, height) = select_terminal_size();
    let speed_level = show_arcade_start_menu(width, height);

    println!("\nAudio file check:");
    let sounds = [("eat.mp3", "Eating sound"), ("gameover.mp3", "Game over sound")];
    for (file, desc) in &sounds {
        if std::path::Path::new(file).exists() {
            println!("  OK  {} - {}", file, desc);
        } else {
            println!("  WARN {} not found - using terminal beep", file);
        }
    }

    let (term_width, term_height) = size().unwrap_or((80, 24));
    println!("\nTerminal: {}x{}", term_width, term_height);

    // Warn about small terminal but continue
    if term_width < 15 || term_height < 8 {
        println!("Warning: Terminal is small: {}x{} - Game may not display properly", term_width, term_height);
        println!("Recommended minimum: 15x8");
    }

    // Use the selected size, but clamp to the actual terminal size to avoid out-of-bounds
    let mut width = width;
    let mut height = height;
    // Get actual terminal size
    let (term_width, term_height) = size().unwrap_or((80, 24));
    if width > term_width { width = term_width; }
    if height > term_height { height = term_height; }
    // Minimum sensible playfield
    width = width.max(15);
    height = height.max(8);

    println!("Starting {}x{} game...", width, height);
    thread::sleep(Duration::from_secs(1));

    enable_raw_mode().unwrap();
    let mut stdout = stdout();
    execute!(stdout, Clear(ClearType::All), Hide).unwrap();

    // Get actual terminal size and limit game to selected size
    let (term_width, term_height) = size().unwrap();

    // Clear entire terminal first
    for y in 0..term_height {
        for x in 0..term_width {
            stdout.queue(MoveTo(x, y)).unwrap();
            stdout.queue(SetBackgroundColor(Color::Black)).unwrap();
            stdout.queue(Print(" ")).unwrap();
        }
    }
    stdout.flush().unwrap();

    // Force terminal to use selected size by clearing everything beyond it
    if width < term_width || height < term_height {
        // Clear any extra space beyond selected size
        for y in height..term_height {
            for x in 0..term_width {
                stdout.queue(MoveTo(x, y)).unwrap();
                stdout.queue(SetBackgroundColor(Color::Black)).unwrap();
                stdout.queue(Print(" ")).unwrap();
            }
        }
        for y in 0..height {
            for x in width..term_width {
                stdout.queue(MoveTo(x, y)).unwrap();
                stdout.queue(SetBackgroundColor(Color::Black)).unwrap();
                stdout.queue(Print(" ")).unwrap();
            }
        }
        stdout.flush().unwrap();
    }

    let mut game = Game::new(width, height, speed_level);
    game.draw_borders();
    
    if game.music_enabled {
        game.audio.start_background_music();
    }

    let mut should_exit = false;
    
    while !should_exit {
        if event::poll(Duration::from_millis(120)).unwrap() {
            match event::read().unwrap() {
                Event::Key(key_event) => {
                    if game.game_over_menu {
                        if !game.handle_menu_input(&key_event) {
                            should_exit = true;
                        }
                    } else {
                        match key_event.code {
                            KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('W') => {
                                if game.snake.direction.1 == 0 {
                                    game.snake.direction = (0, -1);
                                }
                            },
                            KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') => {
                                if game.snake.direction.1 == 0 {
                                    game.snake.direction = (0, 1);
                                }
                            },
                            KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('A') => {
                                if game.snake.direction.0 == 0 {
                                    game.snake.direction = (-1, 0);
                                }
                            },
                            KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('D') => {
                                if game.snake.direction.0 == 0 {
                                    game.snake.direction = (1, 0);
                                }
                            },
                            KeyCode::Esc => {
                                game.audio.stop_background_music();
                                game.game_over = true;
                                game.game_over_menu = true;
                                game.menu_selection = 0;
                            },
                            KeyCode::Char('r') | KeyCode::Char('R') => {
                                game = Game::new(width, height, speed_level);
                                game.draw_borders();
                            },
                            KeyCode::Char('e') | KeyCode::Char('E') => {
                                game.emoji_mode = !game.emoji_mode;
                            },
                            KeyCode::Char('m') | KeyCode::Char('M') | KeyCode::Char('0') => {
                                game.music_enabled = !game.music_enabled;
                                if game.music_enabled {
                                    game.audio.start_background_music();
                                } else {
                                    game.audio.stop_background_music();
                                }
                            },
                            KeyCode::Char('t') | KeyCode::Char('T') => {
                                game.audio.play_mp3("eat.mp3");
                            },
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }

        if game.game_over_menu {
            game.draw_game_over_menu();
        } else if !game.game_over {
            game.update();
            game.draw();
        }

        let delay = if game.game_over_menu { 100 } else { game.get_speed_delay() };
        thread::sleep(Duration::from_millis(delay));
    }

    game.wait_for_game_over_sound();
    
    // Clear screen with black background before exiting
    execute!(stdout, Clear(ClearType::All)).unwrap();
    stdout.queue(SetBackgroundColor(Color::Grey)).unwrap();
    for y in 0..height {
        for x in 0..width {
            stdout.queue(MoveTo(x, y)).unwrap();
            stdout.queue(Print(" ")).unwrap();
        }
    }
    stdout.flush().unwrap();
    
    stdout.queue(ResetColor).unwrap();
    execute!(stdout, Show).unwrap();
    disable_raw_mode().unwrap();

    println!("\nGAME OVER!");
    println!("Final Score: {}", game.score);
    println!("Thanks for playing!");
}