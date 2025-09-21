use std::io::Write;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub struct AudioSystem {
    game_over_playing: Arc<Mutex<bool>>,
    background_music_playing: Arc<Mutex<bool>>,
}

impl AudioSystem {
    pub fn new() -> Self {
        AudioSystem {
            game_over_playing: Arc::new(Mutex::new(false)),
            background_music_playing: Arc::new(Mutex::new(false)),
        }
    }

    pub fn play_mp3(&self, file_path: &str) {
        if !std::path::Path::new(file_path).exists() {
            self.beep();
            return;
        }

        let path = file_path.to_string();
        let is_gameover = file_path.contains("gameover");
        let playing_flag = if is_gameover {
            Some(Arc::clone(&self.game_over_playing))
        } else {
            None
        };

        thread::spawn(move || {
            if let Some(flag) = &playing_flag {
                *flag.lock().unwrap() = true;
            }

            let mut played = false;

            // Windows
            #[cfg(target_os = "windows")]
            {
                if let Ok(_) = Command::new("powershell")
                    .args(&[
                        "-Command",
                        &format!("$player = New-Object System.Media.SoundPlayer '{}'; $player.PlaySync()", path)
                    ])
                    .output() {
                    played = true;
                }

                if !played {
                    if let Ok(mut child) = Command::new("cmd")
                        .args(&["/c", "start", "/min", "wmplayer", &path])
                        .spawn() {
                        if is_gameover {
                            thread::sleep(Duration::from_secs(2)); // Wait for game over sound
                        }
                        let _ = child.wait();
                        played = true;
                    }
                }
            }

            // macOS
            #[cfg(target_os = "macos")]
            {
                if let Ok(mut child) = Command::new("afplay").arg(&path).spawn() {
                    let _ = child.wait(); // Wait for completion
                    played = true;
                } else if let Ok(mut child) = Command::new("open").arg(&path).spawn() {
                    if is_gameover {
                        thread::sleep(Duration::from_secs(2));
                    }
                    let _ = child.wait();
                    played = true;
                }
            }

            // Linux
            #[cfg(target_os = "linux")]
            {
                let players = ["mpg123", "ffplay", "paplay", "aplay", "cvlc", "mplayer"];
                for player in &players {
                    let mut cmd = Command::new(player);
                    match player {
                        &"ffplay" => { cmd.args(&["-nodisp", "-autoexit", "-loglevel", "quiet", &path]); },
                        &"mpg123" => { cmd.args(&["-q", &path]); },
                        &"cvlc" => { cmd.args(&["--play-and-exit", "--intf", "dummy", &path]); },
                        &"mplayer" => { cmd.args(&["-really-quiet", &path]); },
                        _ => { cmd.arg(&path); }
                    }

                    if let Ok(mut child) = cmd.spawn() {
                        let _ = child.wait(); // Wait for completion
                        played = true;
                        break;
                    }
                }
            }

            if !played {
                let _ = std::io::stdout().write_all(b"\x07");
                let _ = std::io::stdout().flush();
            }

            if let Some(flag) = playing_flag {
                *flag.lock().unwrap() = false;
            }
        });
    }

    pub fn beep(&self) {
        print!("\x07");
        let _ = std::io::stdout().flush();
    }

    pub fn multi_beep(&self, count: u8) {
        for _ in 0..count {
            self.beep();
            thread::sleep(Duration::from_millis(100));
        }
    }

    pub fn is_game_over_playing(&self) -> bool {
        *self.game_over_playing.lock().unwrap()
    }

    pub fn start_background_music(&self) {
        let playing_flag = Arc::clone(&self.background_music_playing);
        
        if *playing_flag.lock().unwrap() {
            return;
        }
        
        *playing_flag.lock().unwrap() = true;
        
        thread::spawn(move || {
            loop {
                if !*playing_flag.lock().unwrap() {
                    break;
                }
                
                let music_files = ["arcade.mp3"];
                let mut played = false;
                
                for music_file in &music_files {
                    if std::path::Path::new(music_file).exists() {
                        // macOS
                        #[cfg(target_os = "macos")]
                        {
                            if let Ok(mut child) = Command::new("afplay").arg(music_file).spawn() {
                                while child.try_wait().unwrap_or(None).is_none() {
                                    if !*playing_flag.lock().unwrap() {
                                        let _ = child.kill();
                                        break;
                                    }
                                    thread::sleep(Duration::from_millis(100));
                                }
                                played = true;
                                break;
                            }
                        }
                        
                        // Linux
                        #[cfg(target_os = "linux")]
                        {
                            let players = ["mpg123", "ffplay", "paplay", "aplay"];
                            for player in &players {
                                let mut cmd = Command::new(player);
                                match player {
                                    &"ffplay" => { cmd.args(&["-nodisp", "-autoexit", "-loglevel", "quiet", music_file]); },
                                    &"mpg123" => { cmd.args(&["-q", music_file]); },
                                    _ => { cmd.arg(music_file); }
                                }
                                
                                if let Ok(mut child) = cmd.spawn() {
                                    while child.try_wait().unwrap_or(None).is_none() {
                                        if !*playing_flag.lock().unwrap() {
                                            let _ = child.kill();
                                            break;
                                        }
                                        thread::sleep(Duration::from_millis(100));
                                    }
                                    played = true;
                                    break;
                                }
                            }
                        }
                        
                        // Windows
                        #[cfg(target_os = "windows")]
                        {
                            if let Ok(mut child) = Command::new("powershell")
                                .args(&[
                                    "-Command",
                                    &format!("$player = New-Object System.Media.SoundPlayer '{}'; $player.PlaySync()", music_file)
                                ])
                                .spawn() {
                                while child.try_wait().unwrap_or(None).is_none() {
                                    if !*playing_flag.lock().unwrap() {
                                        let _ = child.kill();
                                        break;
                                    }
                                    thread::sleep(Duration::from_millis(100));
                                }
                                played = true;
                                break;
                            }
                        }
                    }
                }
                
                if !played {
                    for _ in 0..3 {
                        if !*playing_flag.lock().unwrap() {
                            break;
                        }
                        print!("\x07");
                        let _ = std::io::stdout().flush();
                        thread::sleep(Duration::from_millis(200));
                    }
                    thread::sleep(Duration::from_secs(2));
                }
            }
        });
    }

    pub fn stop_background_music(&self) {
        let mut flag = self.background_music_playing.lock().unwrap();
        if *flag {
            *flag = false;
        }
    }

}
