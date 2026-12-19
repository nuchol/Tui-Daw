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

pub struct ChannelRack;
impl ChannelRack {
    pub fn new() -> Self {
        Self
    }

    pub fn add_channel(&mut self, ctx: ViewCtx) -> ProjectCommand {
        // TODO: TEMP
        let inst = Synth::new(16, Params::default(), ctx.project.sample_rate());
        ProjectCommand::AddChannel { instrument: Box::new(inst) }
    }
}

impl Window for ChannelRack {
    fn title(&self) -> &str { " Channel Rack " }

    fn render(&mut self,
        frame: &mut Frame,
        area: Rect,
        focused: bool,
        ctx: ViewCtx
    ) {
        frame.render_stateful_widget(ChannelRackWidget::new(ctx), area, self);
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

pub struct ChannelRackWidget<'a> {
    ctx: ViewCtx<'a>,
}

impl<'a> ChannelRackWidget<'a> {
    pub fn new(ctx: ViewCtx<'a>) -> Self {
        Self { ctx }
    }
}

impl StatefulWidget for ChannelRackWidget<'_> {
    type State = ChannelRack;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let normal = self.ctx.theme.get(ThemeKey::Normal);

        for (i, ch) in self.ctx.project.channels().iter().enumerate() {
            // don't draw past the bottom of the area
            if i as u16 >= area.height {
                break;
            }
            let y = area.y + i as u16;

            let (active_char, active_key) = if ch.active() {
                ('󰝥', ThemeKey::ChannelRackActive)
            } else {
                ('󰝦', ThemeKey::ChannelRackDisabled)
            };

            let line = Line::from(vec![
                Span::styled(format!("{active_char} "), self.ctx.theme.get(active_key)),
                Span::styled(format!("Pan:{:+.2} ", ch.pan()), normal),
                Span::styled(format!("V:{:>3}% ", (ch.volume() * 100.0).round() as u16), normal),
                Span::styled(ch.name().to_string(), normal),
                // more data later, e.g.:
                // Span::styled(format!(" {}", ch.instrument_kind()), dim),
            ]);

            buf.set_line(area.x, y, &line, area.width);
        }
    }
}

