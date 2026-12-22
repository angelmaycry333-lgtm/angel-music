
#[derive(Clone)]
pub struct Track {
    pub title: &'static str,
    pub artist: &'static str,
    pub duration: &'static str,
}

pub fn tracks() -> Vec<Track> {
    vec![
        Track {
            title: "Midnight",
            artist: "ANGEL MUSIC",
            duration: "3:42",
        },
        Track {
            title: "Dreams",
            artist: "ANGEL MUSIC",
            duration: "2:58",
        },
        Track {
            title: "Night Drive",
            artist: "ANGEL MUSIC",
            duration: "4:12",
        },
        Track {
            title: "Memories",
            artist: "ANGEL MUSIC",
            duration: "3:26",
        },
        Track {
            title: "Lost",
            artist: "ANGEL MUSIC",
            duration: "3:51",
        },
        Track {
            title: "After Dark",
            artist: "ANGEL MUSIC",
            duration: "4:05",
        },
    ]
}
