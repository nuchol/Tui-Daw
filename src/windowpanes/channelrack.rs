use ratatui::{
    Frame,
    layout::Rect,
};

use crate::{
    input::{EditorCommand, LocalCommand, UniversalCommand},
    theme::ResolvedTheme,
    windowpanes::window::Window,
};

struct Channel {
    mute: bool,
    solo: bool,
    track_id: u32,
    name: String,
}

impl Channel {
    fn new() -> Self {
        let track_id = 
        Self {
            mute: false,
            solo: false,
            track_id,
            name: format!("Placeholder track {}", track_id.to_str()),
        }
    }
}

pub struct ChannelRack {
    channels: Vec<Channel>,
}

impl ChannelRack {
    pub fn new() -> Self {
        Self { channels: Vec::new() }
    }

    pub fn add_channel(&mut self) {
        let c = Channel {};
        self.channels.push();
    }
}

impl Window for ChannelRack {
    fn title(&self) -> &str { " Channel Rack " }

    fn render(&mut self,
        frame: &mut Frame,
        area: Rect,
        focused: bool,
        theme: &ResolvedTheme
    ) {
        // frame.render_stateful_widget(
        //     PianoRollWidget::new(theme),
        //     area,
        //     self,
        // );
    }
    
    fn handle_universal(&mut self, cmd: UniversalCommand) {
        match cmd {
            UniversalCommand::Horizontal { count, dir } => (),
            UniversalCommand::Vertical { count, dir } => (),
            UniversalCommand::Next { count, dir } => (),

            _ => ()
        }
    }

    fn handle_input(&mut self, cmd: LocalCommand) -> Option<EditorCommand> {
        None
    }
}
