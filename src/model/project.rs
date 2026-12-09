use crate::model::channel::{self, Channel};

pub struct Project {
    title: String,
    bpm: u32,
    sample_rate: f32,
    channels: Vec<Channel>,

    next_track_id: u32,
}

impl Project {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            title: String::from("Untitled Project"),
            bpm: 120,
            sample_rate,
            channels: Vec::new(),
            
            next_track_id: 0,
        }
    }

    // TODO: Clearly temp
    pub fn next_track_id(&mut self) -> u32 {
        self.next_track_id += 1;
        self.next_track_id - 1
    }

    pub fn new_channel(&mut self, channel: Channel) {
        self.channels.push(channel);
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn bpm(&self) -> u32 {
        self.bpm
    }

    pub fn sample_rate(&self) -> f32 {
        self.sample_rate
    }

    pub fn channels(&self) -> &[Channel] {
        &self.channels
    }
}
