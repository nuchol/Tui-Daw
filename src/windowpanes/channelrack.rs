use ratatui::{
    Frame,
    layout::Rect,
    crossterm::event::KeyCode,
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

    }
    
    fn handle_universal(&mut self, cmd: UniversalCommand, ctx: ViewCtx) {
        match cmd {
            UniversalCommand::Horizontal { count, dir } => (),
            UniversalCommand::Vertical { count, dir } => (),
            UniversalCommand::Next { count, dir } => {
            },

            _ => ()
        }
    }

    fn handle_input(&mut self, cmd: LocalCommand, ctx: ViewCtx) -> Option<EditorCommand> {
        match cmd {
            LocalCommand::KeyPress { count, key } => {
                match key {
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
