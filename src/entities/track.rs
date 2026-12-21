use std::{path::PathBuf, time::Duration};

#[derive(Debug, Default)]
pub struct Track {
    pub title: String,
    //maybe extract in the future 'ej: get_picture' because save a image i dont want save the image
    //here
    pub picture: Option<Vec<u8>>,
    pub path: PathBuf,
    pub total_duration: Option<Duration>,
}
