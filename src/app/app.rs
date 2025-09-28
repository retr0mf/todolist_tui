use super::types::Todo;
use crate::{ABOUT_STRING, VERSION};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::Flex;
use ratatui::prelude::Constraint;
use ratatui::prelude::Layout;
use ratatui::prelude::Rect;
use ratatui::{
    DefaultTerminal, Frame,
    style::Stylize, // !
    text::Line,
    widgets::{Block, BorderType, Paragraph},
};

#[derive(Default)]
enum AppState {
    #[default]
    Main,
    About,
    New,
}

#[derive(Default)]
pub struct App {
    state: AppState,
    version: &'static str,
    todos: Vec<Todo>,
    is_running: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            version: VERSION,
            ..Default::default()
        }
    }

    pub fn run(&mut self, mut terminal: DefaultTerminal) -> Result<(), ()> {
        self.is_running = true;

        while self.is_running {
            match &self.state {
                AppState::Main => {
                    terminal.draw(|frame| self.render_main(frame)).unwrap();
                }
                AppState::About => {
                    terminal
                        .draw(|frame| self.render_about_window(frame))
                        .unwrap();
                }
                AppState::New => {
                    terminal
                        .draw(|frame| self.render_new_window(frame))
                        .unwrap();
                }
                _ => {}
            }
            self.handle_crossterm_events();
        }
        Ok(())
    }

    fn center_vertical(area: Rect, height: u16) -> Rect {
        let [area] = Layout::vertical([Constraint::Length(height)])
            .flex(Flex::Center)
            .areas(area);
        area
    }

    fn render_new_window(&mut self, frame: &mut Frame) {
        // let wnd_block = Block::bordered().border_type(BorderType::Rounded);
    }

    fn render_main(&mut self, frame: &mut Frame) {
        let main_layout: Block = Block::bordered().border_type(BorderType::Rounded);

        frame.render_widget(&main_layout, frame.area());
    }

    fn render_about_window(&mut self, frame: &mut Frame) {
        let wnd_pargph = Paragraph::new(Line::from(ABOUT_STRING))
            .block(Block::bordered().border_type(BorderType::Rounded))
            .centered();

        frame.render_widget(wnd_pargph, frame.area());
    }

    fn handle_crossterm_events(&mut self) {
        match event::read().unwrap() {
            Event::Key(key) if key.kind == KeyEventKind::Press => self.on_key_press(key),
            _ => {}
        }
    }

    fn on_key_press(&mut self, key: KeyEvent) {
        match (key.modifiers, key.code) {
            (_, KeyCode::Char('q'))
            | (KeyModifiers::CONTROL, KeyCode::Char('C') | KeyCode::Char('c')) => self.quit(),

            (KeyModifiers::CONTROL, KeyCode::Char('v') | KeyCode::Char('V')) => {
                self.state = AppState::About
            }
            _ => {}
        }
    }

    fn quit(&mut self) {
        self.is_running = false;
    }
}
