//! todui — a fast, keyboard-driven todo list for the terminal.

mod app;
mod date;
mod model;
mod ui;

use std::io::{self, Stdout};

use crossterm::event::{self, Event};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use app::App;

fn main() -> io::Result<()> {
    // tiny --help / --version so it behaves like a normal CLI
    if let Some(arg) = std::env::args().nth(1) {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("{}", help_text());
                return Ok(());
            }
            "-V" | "--version" => {
                println!("todui {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            other => {
                eprintln!("todui: unknown argument '{other}' (try --help)");
                std::process::exit(2);
            }
        }
    }

    let mut terminal = setup_terminal()?;
    let result = run(&mut terminal);
    restore_terminal(&mut terminal)?;
    result
}

fn run(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> io::Result<()> {
    let mut app = App::new(model::load());
    while !app.should_quit {
        terminal.draw(|f| ui::draw(f, &app))?;
        if let Event::Key(key) = event::read()? {
            // some platforms report key release events too; only act on presses
            if key.kind == event::KeyEventKind::Release {
                continue;
            }
            app.on_key(key);
        }
    }
    Ok(())
}

fn setup_terminal() -> io::Result<Terminal<CrosstermBackend<Stdout>>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    Terminal::new(CrosstermBackend::new(stdout))
}

fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> io::Result<()> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

fn help_text() -> String {
    format!(
        "todui {ver} — keyboard-driven todo list TUI

USAGE:
    todui            launch the app
    todui --help     show this help
    todui --version  show version

KEYS:
    j / Left         previous group        ; / Right   next group
    k / Down         move down             l / Up      move up
    Enter            toggle complete       type ...    live search
    Esc              clear search / cancel input
    Ctrl+N           new task              Ctrl+E      edit task text
    Ctrl+P           cycle priority        Ctrl+D      set/clear due date
    Ctrl+X / Del     delete task
    Ctrl+T           new group             Ctrl+R      rename group
    Ctrl+W           delete group          Ctrl+H/Tab  show/hide completed
    Ctrl+Q           quit

DATA:
    {data}
    (override with $TODUI_DATA_FILE)",
        ver = env!("CARGO_PKG_VERSION"),
        data = model::data_file().display(),
    )
}
