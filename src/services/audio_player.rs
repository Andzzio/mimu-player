use std::{fs::File, io::BufReader, path::PathBuf};

use rodio::Source;

pub struct AudioPlayer;

impl AudioPlayer {
    pub fn play_track(path: PathBuf) {
        let Ok(handle) = rodio::DeviceSinkBuilder::open_default_sink() else {
            return;
        };
        let Ok(file) = File::open(path) else {
            return;
        };
        let buffer = BufReader::new(file);
        let Ok(source) = rodio::Decoder::try_from(buffer) else {
            return;
        };
        let player = rodio::Player::connect_new(handle.mixer());
        player.append(source.buffered());
        player.sleep_until_end();
    }
}
