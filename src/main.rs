// rrun; main.rs

// -- setup ---

use std::io::{stdin, stdout, Write};
use std::process::{Command, Stdio};

use termion::{clear, color, cursor};
use termion::event::Key;
use termion::input::TermRead;
use termion::raw::IntoRawMode;

mod config;
use config::{apps, App};

// -- rendering ---

fn render(apps: &[App], selected: usize) {
    print!("{}{}", clear::All, cursor::Goto(1,1));
    
    for (i, app) in apps.iter().enumerate() {
        if i == selected {
            print!("{}> {} | {}\r\n", color::Fg(color::Green), app.name, app.command);
        } else {
            print!("{}  {} | {}\r\n", color::Fg(color::Reset), app.name, app.command);
        }
    }
}

// -- input handling ---

fn input(apps: &[App], selected: &mut usize, stdout: &mut impl Write) {
    let stdin = stdin();
    let len = apps.len();

    for key in stdin.keys() {
        match key.unwrap() {
            Key::Char('j') | Key::Down => *selected = (*selected + 1) % len,
            Key::Char('k') | Key::Up => *selected = (*selected + len - 1) % len,
            Key::Char('\n') => {
                run(&apps[*selected]);
                break;
            }
            Key::Char('q') | Key::Esc | Key::Ctrl('c') => {
                print!("\n\n{}exiting rrun...\r\n", color::Fg(color::LightRed));
                break;
            }
            _ => (),
        }

        render(apps, *selected);
        stdout.flush().unwrap();
    }
}

// -- execution ---

fn run(app: &App) {
    if let Err(err) = Command::new("sh").arg("-c").arg(app.command)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        print!("\n\n{}failed to launch {}: {}\r\n", color::Fg(color::LightRed), app.name, err);
    }
}

// -- main loop ---

fn main() {
    let mut stdout = stdout().into_raw_mode().unwrap();
    let apps = apps();
    let mut selected: usize = 0;

    if apps.is_empty() {
        print!("{}{}", clear::All, cursor::Goto(1,1));
        print!("{}no apps configured.\r\n", color::Fg(color::LightRed));
        return;
    }

    print!("{}", cursor::Hide);
    render(&apps, selected);
    stdout.flush().unwrap();

    input(&apps, &mut selected, &mut stdout);
    print!("{}", cursor::Show);
    stdout.flush().unwrap();
}
