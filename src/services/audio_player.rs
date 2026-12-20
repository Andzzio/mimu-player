use std::{fs::File, io::BufReader, path::PathBuf};

use rodio::{MixerDeviceSink, Player, Source};
use tracing::debug;

pub struct AudioPlayer {
    pub player: Player,
}
impl AudioPlayer {
    pub fn new(handler: &MixerDeviceSink) -> Self {
        let player = rodio::Player::connect_new(handler.mixer());
        Self { player }
    }
}

impl AudioPlayer {
    pub fn play_track(&self, path: PathBuf) {
        self.player.play();
        let Ok(file) = File::open(path) else {
            return;
        };
        debug!("File opened");
        let buffer = BufReader::new(file);
        debug!("File readed");
        let Ok(source) = rodio::Decoder::try_from(buffer) else {
            return;
        };
        debug!("File decoded");
        self.player.append(source.buffered());
        debug!("Track added");
        self.player.sleep_until_end();
        debug!("Track end");
        self.player.pause();
    }
    pub fn pause(&self) {
        self.player.pause();
    }
    pub fn resume(&self) {
        self.player.play();
    }
    pub fn stop(&self) {
        self.player.stop();
    }
}
