use crate::engine::processors::{ Processor, Instrument, NoteEvent };

pub struct Track {
    pub instrument: Box<dyn Instrument>,
    pub gain: f32,
    pub pan: f32,
    pub buffer: Vec<f32>,
    pub effects: Vec<Box<dyn Processor + Send>>,
}

impl Track {
    pub fn new(instrument: Box<dyn Instrument>, buf_size: usize) -> Self {
        Self {
            instrument,
            gain: 0.0,
            pan: 0.0,
            buffer: vec![0.0; buf_size],
            effects: Vec::new(),
        }
    }

    pub fn set_instrument(&mut self, instrument: Box<dyn Instrument>) {
        self.instrument = instrument;
    }

    pub fn set_gain(&mut self, gain: f32) {
        self.gain = gain;
    }

    pub fn set_pan(&mut self, pan: f32) {
        self.pan = pan.clamp(-1.0, 1.0);
    }

    pub fn add_effect(&mut self, effect: Box<dyn Processor + Send>) -> usize {
        self.effects.push(effect);
        self.effects.len() - 1
    }

    pub fn remove_effect(&mut self, effect_id: usize) {
        self.effects.swap_remove(effect_id);
    }

    pub fn handle_event(&mut self, event: NoteEvent) {
        self.instrument.handle_event(event);
    }

    pub fn set_param(&mut self, id: u32, value: f32) {
        self.instrument.set_param(id, value);
    }
}
