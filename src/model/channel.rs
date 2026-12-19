pub struct Channel {
    active: bool,
    muted: bool,
    soloed: bool,
    volume: f32,
    pan: f32,

    track_id: u32,
    name: String,
}

impl Channel {
    pub fn new(track_id: u32) -> Self {
        Self {
            active: true,
            muted: false,
            soloed: false,
            volume: 0.8,
            pan: 0.0,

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

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn pan(&self) -> f32 {
        self.pan
    }

}
