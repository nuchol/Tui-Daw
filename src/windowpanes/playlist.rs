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

pub struct Playlist {
    cells_per_beat: u16,
    beats_per_bar: u16,
    ticks_per_beat: u32,
}

impl Playlist {
    pub fn new() -> Self {
        Self {
            cells_per_beat: 4,
            beats_per_bar: 4,
            ticks_per_beat: 960,
        }
    }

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
    bar_div_style: Style,
    add_style: Style,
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
            bar_div_style: ctx.theme.get(ThemeKey::PlaylistBarSeparator),
            add_style: ctx.theme.get(ThemeKey::PlaylistAddStyle),
        }
    }

    fn render_bar_numbers(&self, area: Rect, buf: &mut Buffer, state: &Playlist) {
        for col in 0..area.width {
            // Absolute column index from the beginning of the piece.
            // let abs_col = col + Self::ticks_to_cells(state.scroll.0, state);
            let abs_col = col;

            let is_bar = abs_col % (state.beats_per_bar * state.cells_per_beat) == 0;
            let is_num = (abs_col.saturating_sub(1)) % (state.beats_per_bar * state.cells_per_beat) == 0;

            let (label, style) = if is_bar {
                ("▎".into(), self.bar_div_style)
            } else if is_num {
                let bar_num = abs_col / (state.beats_per_bar * state.cells_per_beat) + 1;
                (bar_num.to_string(), self.bar_div_style)
            } else {
                continue;
            };

            for (i, ch) in label.chars().enumerate() {
                let x = area.x + col + i as u16;

                if x < area.x + area.width {
                    buf[(x, area.y)]
                        .set_char(ch)
                        .set_style(style);
                }
            }
        }
    }

    fn render_track_info(&self, area: Rect, buf: &mut Buffer, state: &mut Playlist) {
        let normal = self.ctx.theme.get(ThemeKey::Normal);
        let mut y = 1;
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
                Span::styled(" M  ", if ch.muted() { self.mute_style } else { self.data_text_style }),
                Span::styled("S", if ch.soloed() { self.solo_style } else { self.data_text_style }),
            ]);

            if buf.area().height <= area.y + y { return }
            buf.set_line(area.x + 1, area.y + y, &modifier_line, area.width);
            y += 1;

            let volume_line = Line::from(vec![
                Span::styled(format!("V:{:>3}%  ", (ch.volume() * 100.0).round() as u16), self.data_text_style),
                Span::styled(format!("Pan:{:+.2}", ch.pan()), self.data_text_style),
            ]);

            if buf.area().height <= area.y + y { return }
            buf.set_line(area.x + 1, area.y + y, &volume_line, area.width);
            y += 2;

            let divider = Line::styled("─".repeat(area.width as usize), self.divider_style);

            if buf.area().height <= area.y + y { return }
            buf.set_line(area.x, area.y + y, &divider, area.width);
            y += 1;
        }

        if buf.area().height <= area.y + y { return }
        let add_track = Line::styled("+ Add Track", self.add_style);
        buf.set_line(area.x + 1, area.y + y, &add_track, area.width);
    }
}

impl StatefulWidget for PlaylistWidget<'_> {
    type State = Playlist;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let track_width = 25;

        let track_area = Rect {
            width: track_width,
            ..area
        };

        let bar_num_area = Rect {
            x: area.x + track_width,
            height: 1,
            width: area.width - track_width,
            ..area
        };

        self.render_bar_numbers(bar_num_area, buf, state);
        self.render_track_info(track_area, buf, state);

        for y in 0..track_area.height {
            buf[(track_area.x + track_width, track_area.y + y)]
                .set_char('│').set_style(self.data_text_style);
        }
    }
}

