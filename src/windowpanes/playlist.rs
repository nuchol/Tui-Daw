use ratatui::style::Style;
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

    mute_style: Style,
    solo_style: Style,
    divider_style: Style,
    data_text_style: Style,
    disabled_style: Style,
}

impl<'a> PlaylistWidget<'a> {
    pub fn new(ctx: ViewCtx<'a>) -> Self {
        Self {
            ctx,

            mute_style: ctx.theme.get(ThemeKey::PlaylistMute),
            solo_style: ctx.theme.get(ThemeKey::PlaylistSolo),
            divider_style: ctx.theme.get(ThemeKey::PlaylistDivider),
            data_text_style: ctx.theme.get(ThemeKey::PlaylistDataText),
            disabled_style: ctx.theme.get(ThemeKey::PlaylistTrackDisabled),
        }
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

            if buf.area().height <= area.y + y { return }
            buf.set_line(area.x + 1, area.y + y, &title_line, area.width);
            y += 1;

            let modifier_line = Line::from(vec![
                Span::styled(" M  ", self.mute_style),
                Span::styled("S", self.solo_style),
            ]);

            if buf.area().height <= area.y + y { return }
            buf.set_line(area.x + 1, area.y + y, &modifier_line, area.width);
            y += 1;

            let volume_line = Line::from(vec![
                Span::styled(format!("V:{:>3}%    ", (ch.volume() * 100.0).round() as u16), self.data_text_style),
                Span::styled(format!("Pan:{:+.2}", ch.pan()), self.data_text_style),
            ]);

            if buf.area().height <= area.y + y { return }
            buf.set_line(area.x + 1, area.y + y, &volume_line, area.width);
            y += 1;

            let divider = Line::styled("─".repeat(area.width as usize), self.divider_style);

            if buf.area().height <= area.y + y { return }
            buf.set_line(area.x, area.y + y, &divider, area.width);
            y += 1;
        }
    }
}

impl StatefulWidget for PlaylistWidget<'_> {
    type State = Playlist;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let track_width = 20;

        let track_area = Rect {
            width: track_width,
            ..area
        };

        self.render_track_info(track_area, buf, state);
    }
}

