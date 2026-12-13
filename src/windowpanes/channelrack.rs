use ratatui::{
    Frame,
    crossterm::event::KeyCode,
    layout::Rect,
    widgets::StatefulWidget,
    prelude::Buffer
};

use crate::{
    input::{EditorCommand, LocalCommand, ProjectCommand, UniversalCommand}, instruments::synth::{Params, Synth}, log::{LogLevel, log}, model::viewctx::ViewCtx, theme::ThemeKey, windowpanes::window::Window
};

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
        for (y, ch) in self.ctx.project.channels().iter().enumerate() {
            // let mut line = String::new();
            //
            // line.push_str(if ch.active() { " " } else { " " });
            let (active_char, theme) = if ch.active() {
                ('󰝥', ThemeKey::ChannelRackActive)
            } else {
                ('󰝦', ThemeKey::ChannelRackDisabled)
            };

            buf[(area.x, area.y + y as u16)]
                .set_style(self.ctx.theme.get(theme))
                .set_char(active_char);

            buf[(area.x + 2, area.y + y as u16)]
                .set_style(self.ctx.theme.get(ThemeKey::Normal))
                .set_char('0');
        }
    }
}

