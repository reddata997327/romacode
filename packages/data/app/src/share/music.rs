//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/share/music.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ShareTrack = String /* {
  id: string
  name: string
  mood: string
  bpm: number
  explicit: boolean
  bar: number
  // Where a strong beat (1 or 3) falls in the file, in seconds, measured from its kick drum */; // original: type ShareTrack = {
  id: string
  name: string
  mood: string
  bpm: number
  explicit: boolean
  bar: number
  // Where a strong beat (1 or 3) falls in the file, in seconds, measured from its kick drum
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShareTracksItem {
    pub id: String,
    pub name: String,
    pub mood: String,
    pub beat: String,
}

pub fn shareTracks() -> Vec<ShareTracksItem> {
    vec![
        ShareTracksItem { id: "market", name: "Hold the Block", mood: "Piano stabs and baritone sax", beat: 0.035 },
        ShareTracksItem { id: "models", name: "Rank and File", mood: "Tremolo guitar and horns", beat: 0.15 },
        ShareTracksItem { id: "cache", name: "Cache Hit", mood: "Cold piano and organ", beat: 0.005 },
        ShareTracksItem { id: "newblood", name: "New Blood", mood: "Soul vocal and horn stab", beat: 0.344 },
        ShareTracksItem { id: "cheapshot", name: "Cheap Shot", mood: "Warped Rhodes and bowed bass", beat: 0.324 },
        ShareTracksItem { id: "burn", name: "Burn Through", mood: "Distorted organ and fuzz bass", beat: 1.169 },
        ShareTracksItem { id: "worldwide", name: "Worldwide", mood: "Warped strings and sub bass", beat: 0.015 },
        ShareTracksItem { id: "run-the-board", name: "Run the Board", mood: "Piano stabs and baritone sax", beat: 0.159 },
        ShareTracksItem { id: "top-ten", name: "Top Ten", mood: "Tremolo guitar and horn stabs", beat: 0 },
        ShareTracksItem { id: "clock-in", name: "Clock In", mood: "Vibraphone and muted trumpet", beat: 0.079 },
        ShareTracksItem { id: "day-one", name: "Day One", mood: "Soul vocal chop and horns", beat: 0.015 },
        ShareTracksItem { id: "half-price", name: "Half Price", mood: "Warped Rhodes and bowed bass", beat: 0.029 },
        ShareTracksItem { id: "trillions", name: "Trillions", mood: "Distorted organ and fuzz bass", beat: 0.104 },
        ShareTracksItem { id: "every-time-zone", name: "Every Time Zone", mood: "Warped strings and sub bass", beat: 0.124 },
    ]
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Soundtracks for share videos: 90s East Coast boom-bap rap songs with our own lyrics, for the kinds of data on the
// page: seven of the originals (two explicit), then seven explicit ones. ElevenLabs Music v2.5, one take each with
// custom lyrics, on one grid: 96 BPM, a bar is 2.5 s, a spoken line over the filtered intro (bars 1 and 2), a 4-bar
// verse from 5 s, a 2-bar hook from 15 s, then at about 20 s the closing slides: the originals' own beat carries on
// under them without the vocals, and the explicit set drops into a heavier one. Each runs 6.25 s past that point,
// fading out, loudness-matched to -14 LUFS. public/share-music has the files.

// `bar` and `verse` are seconds (one bar, and where the verse and the full beat start); `length` is where the track stops.
 the cuts land on these.
  beat: number
  verse: number
  length: number
  url: string
  cover: string
}

// The originals first, as recorded, their own beat carrying on under the closing slides; then the explicit set."#;
