pub struct Channel {
    active: bool,
    muted: bool,
    soloed: bool,
    track_id: u32,
    name: String,
}

impl Channel {
    pub fn new(track_id: u32) -> Self {
        Self {
            active: true,
            muted: false,
            soloed: false,
            track_id,
            name: format!("Placeholder track {}", track_id.to_string()),
        }
    }

    pub fn id(&self) -> u32 { self.track_id }

    pub fn active(&self) -> bool {
        self.active
    }

    pub fn muted(&self) -> bool {
        self.muted
    }

    pub fn soloed(&self) -> bool {
        self.soloed
    }

    pub fn track_id_mut(&self) -> &u32 {
        &self.track_id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

}
