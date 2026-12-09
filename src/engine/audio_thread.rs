use std::sync::mpsc::{Receiver, Sender};

use crate::{engine::{engine::EngineCommand, track::Track}, log};

// Lives on the autio thread
pub struct AudioTread {
    tracks: Vec<Option<Track>>,
    garbage_tx: Sender<Track>,
    block_size: usize,

    l_data: Vec<f32>,
    r_data: Vec<f32>,
}

impl AudioTread {
    pub fn new(garbage_tx: Sender<Track>, block_size: usize, num_tracks: usize) -> Self {
        let mut tracks = Vec::new();
        tracks.resize_with(num_tracks, || None);

        Self {
            tracks, 
            garbage_tx,
            block_size,

            l_data: vec![0.0f32; block_size],
            r_data: vec![0.0f32; block_size],
        }
    }
    
    pub fn process_loop(
        &mut self,
        data: &mut [f32],
        channels: usize,
        cmd_rx: &Receiver<EngineCommand>,
    ) {
        while let Ok(cmd) = cmd_rx.try_recv() {
            self.handle_event(cmd);
        }

        for chunk in data.chunks_mut(self.block_size * channels) {
            let frames = chunk.len() / channels;
            self.process_tracks();

            let (l, r) = (&mut self.l_data[..frames], &mut self.r_data[..frames]);

            for (i, frame) in chunk.chunks_mut(channels).enumerate() {
                match channels {
                    1 => frame[0] = 0.5 * (l[i] + r[i]),
                    _ => {
                        frame[0] = l[i].clamp(-1.0, 1.0);
                        frame[1] = r[i].clamp(-1.0, 1.0);
                        for extra in &mut frame[2..] { *extra = 0.0; }
                    },
                }
            }
        }
    }

    fn process_tracks(&mut self) {
        self.l_data.fill(0.0);
        self.r_data.fill(0.0);

        let n = self.l_data.len();

        for track in self.tracks.iter_mut().flatten() {
            let buf = &mut track.buffer[..n];
            track.instrument.process(buf);
            // for fx in &mut t.effects { fx.process(buf); }

            // Linear pan law
            let pan = track.pan * 0.5 + 0.5; // From -1 to 1 -> 0 to 1
            let (gain_l, gain_r) = (1. - pan, pan);

            for i in 0..n {
                self.l_data[i] += buf[i] * gain_l;
                self.r_data[i] += buf[i] * gain_r;
            }
        }
    }

    pub fn handle_event(&mut self, cmd: EngineCommand) {
        log::log(format!("AudioThread cmd: {:?}", cmd), log::LogLevel::INFO);
        match cmd {
            EngineCommand::Note { track_id, event } => {
                if let Some(t) = &mut self.tracks[track_id as usize] {
                    t.handle_event(event);
                }
            },

            EngineCommand::AddTrack { track_id, track } => {
                self.tracks[track_id as usize] = Some(*track);
            },
            EngineCommand::RemoveTrack(id) => {
                if let Some(t) = self.tracks.swap_remove(id as usize) {
                    let _ = self.garbage_tx.send(t);
                }
            }
            EngineCommand::TrackGain { track_id, gain } => {
                if let Some(t) = &mut self.tracks[track_id as usize] {
                    t.set_gain(gain);
                }
            },
            EngineCommand::TrackInstrument { track_id, instrument } => {
                if let Some(t) = &mut self.tracks[track_id as usize] {
                    t.set_instrument(instrument);
                }
            }
            EngineCommand::Param { track_id, id, value } => {
                if let Some(t) = &mut self.tracks[track_id as usize] {
                    t.set_param(id, value);
                }
            }
        };
    }
}
