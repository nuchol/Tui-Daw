use ratatui::text::{Line, Span};
use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use ratatui::widgets::StatefulWidget;
use ratatui::prelude::Buffer;

use crate::input::{EditorCommand, LocalCommand, ProjectCommand, UniversalCommand};
use crate::instruments::synth::{Params, Synth};
use crate::log::{LogLevel, log};
use crate::model::viewctx::ViewCtx;
use crate::theme::ThemeKey;
use crate::windowpanes::window::Window;

pub struct Playlist;
impl Playlist {
    pub fn new() -> Self { Self }

    pub fn add_channel(&mut self, ctx: ViewCtx) -> ProjectCommand {
        // TODO: TEMP
        let inst = Synth::new(16, Params::default(), ctx.project.sample_rate());
        ProjectCommand::AddChannel { instrument: Box::new(inst) }
    }
}

impl Window for Playlist {
    fn title(&self) -> &str { " Playlist " }

    fn render(&mut self,
        frame: &mut Frame,
        area: Rect,
        focused: bool,
        ctx: ViewCtx
    ) {
        frame.render_stateful_widget(PlaylistWidget::new(ctx), area, self);
    }
    
    fn handle_universal(&mut self, cmd: UniversalCommand, ctx: ViewCtx) {
        match cmd {
            UniversalCommand::Horizontal { count, dir } => (),
            UniversalCommand::Vertical { count, dir } => (),
            UniversalCommand::Next { count, dir } => (),

            _ => ()
        }
    }

    fn handle_input(&mut self, cmd: LocalCommand, ctx: ViewCtx) -> Option<EditorCommand> {
        match cmd {
            LocalCommand::KeyPress { count, key } => {
                match key {
                    // TODO: TEMP
                    KeyCode::Enter => {
                        log("Adding channel", LogLevel::INFO);
                        Some(EditorCommand::Project(self.add_channel(ctx)))
                    }

                    _ => None
                }
            }

            _ => None
        }
    }
}

pub struct PlaylistWidget<'a> {
    ctx: ViewCtx<'a>,
}

impl<'a> PlaylistWidget<'a> {
    pub fn new(ctx: ViewCtx<'a>) -> Self {
        Self { ctx }
    }

    fn render_track_info(&self, area: Rect, buf: &mut Buffer, state: &mut Playlist) {
        let normal = self.ctx.theme.get(ThemeKey::Normal);
        let mut y = 0;
        for ch in self.ctx.project.channels() {
            let (active_char, active_key) = if ch.active() {
                ('', ThemeKey::ChannelRackActive)
            } else {
                ('', ThemeKey::ChannelRackDisabled)
            };

            let title_line = Line::from(vec![
                Span::styled(format!("{active_char} "), self.ctx.theme.get(active_key)),
                Span::styled(ch.name().to_string(), normal),
            ]);

            buf.set_line(area.x, area.y + y, &title_line, area.width);
            y += 1;

            let modifier_line = Line::from(vec![
                Span::styled(" M  ", self.ctx.theme.get(active_key)),
                Span::styled("S", self.ctx.theme.get(active_key)),
            ]);

            buf.set_line(area.x, area.y + y, &modifier_line, area.width);
            y += 1;

            let volume_line = Line::from(vec![
                Span::styled(format!("V:{:>3}%    ", (ch.volume() * 100.0).round() as u16), normal),
                Span::styled(format!("Pan:{:+.2}", ch.pan()), normal),
            ]);

            buf.set_line(area.x, area.y + y, &volume_line, area.width);
            y += 1;
        }
    }
}

impl StatefulWidget for PlaylistWidget<'_> {
    type State = Playlist;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let track_width = 40;

        let track_area = Rect {
            x: area.x + 1,
            width: track_width,
            ..area
        };

        self.render_track_info(track_area, buf, state);
    }
}

