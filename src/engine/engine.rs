use std::sync::mpsc::{ self, Receiver, Sender };

use cpal::traits::{ DeviceTrait, HostTrait, StreamTrait };
use crate::engine::{ processors::NoteEvent, track::Track, audio_thread::AudioTread };

pub enum EngineCommand {
    Note { track_id: u32, event: NoteEvent },
    Param { track_id: u32, id: u32, value: f32 },
    TrackGain { track_id: u32, gain: f32 },
    AddTrack {track_id: u32, track: Box<Track> },
    RemoveTrack(u32),
}

pub struct AudioEngine {
    _stream: cpal::Stream,
    cmd_tx: Sender<EngineCommand>,
    garbage_rx: Receiver<Track>,

    sample_rate: f32,
}

impl AudioEngine {
    pub fn new(block_size: usize, num_tracks: usize) -> Self {
        let host = cpal::default_host();
        let device = host.default_output_device().expect("no output device");
        let config = device.default_output_config().expect("no default config");
        let sample_rate = config.sample_rate().0 as f32;
        let channels = config.channels() as usize;
        println!("{:?}", channels);

        let (cmd_tx, cmd_rx) = mpsc::channel::<EngineCommand>();
        let (garbage_tx, garbage_rx) = mpsc::channel::<Track>();

        let mut process_thread = AudioTread::new(garbage_tx, block_size, num_tracks);

        let stream = device
            .build_output_stream(
                &config.into(),
                move |data: &mut [f32], _| {
                    process_thread.process_loop(data, channels, &cmd_rx);
                },
                |err| eprintln!("stream error: {err}"),
                None,
            )
            .expect("failed to build output stream");

        stream.play().expect("failed to start stream");
        Self { _stream: stream, cmd_tx, garbage_rx, sample_rate }
    }

    fn send(&self, cmd: EngineCommand) { let _ = self.cmd_tx.send(cmd); }

    pub fn add_track(&self, track_id: u32, track: Box<Track>) {
        self.send(EngineCommand::AddTrack { track_id, track });
    }

    pub fn remove_track(&self, track_id: u32) {
        self.send(EngineCommand::RemoveTrack(track_id));
    }

    pub fn note_on(&self, track_id: u32, note: u8) {
        self.send(EngineCommand::Note {
            track_id, event: NoteEvent::NoteOn { note }
        });
    }

    pub fn note_off(&self, track_id: u32, note: u8) {
        self.send(EngineCommand::Note {
            track_id, event: NoteEvent::NoteOff { note }
        });
    }

    pub fn set_param(&self, track_id: u32, id: u32, value: f32) {
        self.send(EngineCommand::Param { track_id, id, value });
    }

    pub fn set_track_gain(&self, track_id: u32, gain: f32) {
        self.send(EngineCommand::TrackGain { track_id, gain });
    }

    pub fn collect_garbage(&self) {
        while let Ok(track) = self.garbage_rx.try_recv() { drop(track); }
    }

    pub fn get_sample_rate(&self) -> f32 { self.sample_rate }
}
