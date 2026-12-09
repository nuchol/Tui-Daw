use ratatui::{
    Frame,
    crossterm::event::KeyCode,
    layout::Rect,
    widgets::StatefulWidget,
    prelude::Buffer
};

use crate::{
    input::{EditorCommand, LocalCommand, UniversalCommand, ProjectCommand},
    model::viewctx::ViewCtx,
    windowpanes::window::Window,
    log::{log, LogLevel},
    instruments::synth::{Params, Synth}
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

// TODO:
pub struct ChannelRackWidget;
impl ChannelRackWidget {
    pub fn new(ctx: ViewCtx) -> Self {
        Self
    }
}

impl StatefulWidget for ChannelRackWidget {
    type State = ChannelRack;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        
    }
}

