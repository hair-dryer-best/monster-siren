pub mod local;

use anyhow::ensure;
use serde_with::{DeserializeFromStr, SerializeDisplay};
use std::fmt::{self, Display, Formatter};
use std::str::FromStr;

#[derive(
    PartialEq, Eq, PartialOrd, Debug, Clone, Copy, Ord, Hash, SerializeDisplay, DeserializeFromStr,
)]
pub struct SongCid(u32);

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, SerializeDisplay, DeserializeFromStr,
)]
pub struct AlbumCid(u16);

impl Display for SongCid {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{:06}", self.0)
    }
}

impl Display for AlbumCid {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}", self.0)
    }
}

impl FromStr for SongCid {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        ensure!(
            s.len() == 6 && s.bytes().all(|b| b.is_ascii_digit()),
            "SongCid必须为6位数字: {s}"
        );
        Ok(Self(s.parse::<u32>()?))
    }
}

impl FromStr for AlbumCid {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        ensure!(
            s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit()),
            "AlbumCid必须为4位数字: {s}"
        );
        Ok(Self(s.parse::<u16>()?))
    }
}

#[test]
fn read_and_parser() -> anyhow::Result<()> {
    use crate::data_structure::local::{DownloadStatusJson, InfoJson};
    use crate::path_container::PathContainer;

    let root = tempfile::tempdir()?;
    let path = PathContainer::from_root(root.path());

    let info = InfoJson::try_from(&path)?;
    let download_status = DownloadStatusJson::try_from(&path)?;

    assert!(info.songs.is_empty());
    assert!(info.albums.is_empty());
    assert!(download_status.songs.is_empty());
    assert!(download_status.albums.is_empty());

    Ok(())
}
