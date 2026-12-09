pub struct Channel {
    mute: bool,
    solo: bool,
    track_id: u32,
    name: String,
}

impl Channel {
    pub fn new(track_id: u32) -> Self {
        Self {
            mute: false,
            solo: false,
            track_id,
            name: format!("Placeholder track {}", track_id.to_string()),
        }
    }

    pub fn id(&self) -> u32 { self.track_id }
}
