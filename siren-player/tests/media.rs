use rodio::{Decoder, Source};
use std::{fs::File, path::PathBuf, time::Duration};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

#[test]
fn actual_mp3_flac_aac_alac_vorbis_and_wav_decode_and_seek() {
    for name in [
        "tone.wav",
        "tone.mp3",
        "tone.flac",
        "tone.m4a",
        "tone-alac.m4a",
        "tone.ogg",
    ] {
        let mut decoder = Decoder::try_from(File::open(fixture(name)).unwrap())
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(decoder.next().is_some(), "{name} has no samples");
        decoder
            .try_seek(Duration::from_millis(100))
            .unwrap_or_else(|e| panic!("{name} seek: {e}"));
        assert!(decoder.next().is_some(), "{name} has no samples after seek");
        assert!(decoder.count() > 1_000, "{name} decoded too few samples");
    }
}
#[test]
fn frozen_rodio_stack_reports_real_opus_as_unsupported() {
    // An executable record of the specification conflict, not a claim of Opus support.
    // Remove/change this test only when the owner approves an Opus implementation.
    let result = Decoder::try_from(File::open(fixture("tone.opus")).unwrap());
    assert!(
        result.is_err(),
        "Review the Opus limitation: the upstream decoder behavior changed"
    );
}
#[test]
fn corrupted_media_returns_decode_error_without_hardware() {
    let bytes = std::io::Cursor::new(b"not an audio file".to_vec());
    assert!(Decoder::new(bytes).is_err());
}
