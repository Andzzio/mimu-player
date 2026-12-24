use std::{fs, path::Path};

use lofty::{file::TaggedFileExt, read_from_path, tag::Accessor};

use crate::entities::track::Track;

pub struct TrackLoader;
impl TrackLoader {
    pub fn find_tracks(dir: &Path) -> Vec<Track> {
        let mut tracks = Vec::new();
        if dir.is_dir() {
            let Ok(read_dir) = fs::read_dir(dir) else {
                return tracks;
            };
            for entry in read_dir {
                let Ok(entry) = entry else {
                    return tracks;
                };
                let path = entry.path();
                let Some(extension) = path.extension() else {
                    continue;
                };
                if extension != "mp3" {
                    continue;
                }
                let Ok(tagged_file) = read_from_path(&path) else {
                    continue;
                };
                let Some(id3v2) = tagged_file.primary_tag() else {
                    continue;
                };
                let picture = id3v2.pictures().first().map(|p| p.data().to_vec());
                let mut title = String::from("");
                if let Some(track_name) = id3v2.title() {
                    title = track_name.to_string();
                };
                let music = Track {
                    title,
                    picture,
                    path,
                    total_duration: None,
                };
                tracks.push(music);
            }
        }
        tracks
    }
}
