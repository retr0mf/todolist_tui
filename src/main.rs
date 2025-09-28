mod app;
use app::app::App;

const VERSION: &str = "0.01a";

const ABOUT_STRING: &str =
    "A simple To-Do List TUI(Terminal User Interface) applcation, written in pure Rust.";

fn main() {
    App::new().run(ratatui::init()).unwrap();
    ratatui::restore();
}
