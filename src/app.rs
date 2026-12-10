use std::time::Duration;

use crate::engine::{ track::Track, engine::AudioEngine };
use crate::model::{ viewctx::ViewCtx, channel::Channel };
use crate::theme::{ResolvedTheme, ThemeRegistry};
use crate::widgets::commandline::CommandLine;
use crate::windowpanes::window::{WindowManager, WindowPaneType};
use crate::input::{EditorCommand, Input, ProjectCommand, ResolvedCommand};
use crate::model::project::Project;
use crate::log;

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyEvent, KeyEventKind, KeyCode},
    layout::{ Direction, Layout, Constraint },
};
use color_eyre::eyre::{Ok, Result};

const BLOCK_SIZE: usize = 16;
const MAX_TRACKS: usize = 16;

pub struct App {
    running: bool,
    input: Input,
    windows: WindowManager,
    theme: ResolvedTheme,
    engine: AudioEngine,

    current_project: Project,
}

impl App {
    pub fn new() -> Self {
        // TODO: Add a default theme and fall back to it if no theme file is found
        let src = std::fs::read_to_string("./res/themes/catppuccin.toml")
            .expect("Could not read theme file");
        let theme_registry = ThemeRegistry::from_toml(&src)
            .expect("Could not parse theme file");
        let theme = ResolvedTheme::from_registry(&theme_registry);

        let engine = AudioEngine::new(BLOCK_SIZE, MAX_TRACKS);
        let current_project = Project::new(engine.get_sample_rate());

        // TODO: TEST
        for n in 0..200 {
            log::log(format!("Log: {}", n), log::LogLevel::WARN);
        }

        Self {
            running: true,
            input: Input::default(),
            windows: WindowManager::new(),
            theme,
            engine,

            current_project,
        }
    }

    pub fn run_loop(&mut self, mut terminal: DefaultTerminal) -> Result<()> {
        while self.running {

            if event::poll(Duration::from_millis(16))? &&
                let Event::Key(key) = event::read()? {
                self.handle_keyevent(key);
            }

            terminal.draw(|frame| self.render(frame))?;
        }

        Ok(())
    }

    fn handle_keyevent(&mut self, key: KeyEvent) {
        // TODO: Since escape is being pressed for more than one frame,
        //       all popups are being popped, should be on key pressed.
        if self.windows.is_popup_active()
            && key.code == KeyCode::Esc && key.kind == KeyEventKind::Press {
            self.windows.pop_popup();
        }

        let ctx = ViewCtx { theme: &self.theme, project: &self.current_project };

        if let Some(resolved) = self.input.handle_keypress(key.code) {
            match resolved {
                ResolvedCommand::Editor(cmd) => self.execute_editor_command(cmd),
                ResolvedCommand::Universal(cmd) => self.windows.handle_universal(cmd, ctx),
                ResolvedCommand::Local(cmd) => {
                    if let Some(editor_cmd) = self.windows.handle_input(cmd, ctx) {
                        self.execute_editor_command(editor_cmd);
                    }
                }
            }
        }
    }

    fn execute_editor_command(&mut self, command: EditorCommand) {
        match command {
            EditorCommand::Quit => self.running = false,
            EditorCommand::OpenWindow { display, window } => {
                self.windows.pop_popup();
                match display {
                    WindowPaneType::Popup(sx, sy) => { self.windows.push_popup(window, (sx, sy)); }
                    WindowPaneType::Direction { direction } => {
                        self.windows.split_current_window(direction, window);
                    }
                }
            }
            EditorCommand::Theme(theme) => {
                log::log(format!("TODO: Set theme to \"{}\"", theme), log::LogLevel::INFO);
            }
            EditorCommand::Project(cmd) => {
                self.handle_project_command(cmd);
            }
            
            _ => ()
        };
    }

    fn handle_project_command(&mut self, command: ProjectCommand) {
        match command {
            ProjectCommand::AddChannel { instrument } => {
                let track = Track::new(instrument, BLOCK_SIZE);

                let id = self.current_project.next_track_id();

                let ch = Channel::new(id);
                self.current_project.new_channel(ch);
                self.engine.add_track(id, Box::new(track));
            }

            ProjectCommand::SetChannelInstrument { track_id, instrument } => {
                self.engine.set_track_instrument(track_id, instrument);
            }
            
            ProjectCommand::DeleteChannel(id) => {
                self.engine.remove_track(id);
            }
        }
    }

    fn render(&mut self, frame: &mut Frame) {
        // TODO: Handle too small areas more gracefully
        if frame.area().width < 10 || frame.area().height < 10 {
            return;
        }

        let base_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints(vec![
                Constraint::Percentage(100),
                Constraint::Length(1),
            ])
            .split(frame.area());
        
        let ctx = ViewCtx { theme: &self.theme, project: &self.current_project };

        self.windows.render_layout(frame, base_layout[0], ctx);
        CommandLine::render(frame, base_layout[1], &mut self.input, ctx);
    }
}
