
pub struct Project {
    title: String,
    bpm: u32,

    next_track_id: u32,
}

impl Project {
    pub fn new() -> Self {
        Self {
            title: String::from("Untitled Project"),
            bpm: 120,
            
            next_track_id: 0,
        }
    }

    // TODO: Clearly temp
    pub fn next_track_id(&mut self) -> u32 {
        self.next_track_id
    }
}
