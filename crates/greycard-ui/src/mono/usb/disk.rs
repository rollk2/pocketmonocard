//! A card in a reader, or a folder, as the camera window's camera (§751,
//! §752): a card's `DCIM` folder's files or a folder's own, their pictures,
//! and their bytes, read from the disk.
//! The window imports from the card itself, not from a temporary copy
//! ([`Camera::on_disk`]).

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use super::{Camera, EDGE, Fault, File, Small};
use crate::import::{self, Job};

pub(crate) struct Card {
    /// Where the volume is mounted: the folder that holds `DCIM`. Or the
    /// folder chosen.
    root: PathBuf,
    /// A folder chosen by hand: every photo under it is listed, not the
    /// ones under its `DCIM` alone.
    folder: bool,
}

impl Card {
    pub(crate) fn new(root: PathBuf) -> Card {
        Card {
            root,
            folder: false,
        }
    }

    /// A folder as the source, with its subfolders.
    pub(crate) fn folder(root: PathBuf) -> Card {
        Card { root, folder: true }
    }

    fn path(&self, file: &File) -> PathBuf {
        let mut path = self.root.clone();
        path.extend(&file.folder);
        path.join(&file.name)
    }
}

fn failed(e: impl std::fmt::Display) -> Fault {
    Fault::Failed(e.to_string())
}

impl Camera for Card {
    fn name(&self) -> String {
        self.root
            .file_name()
            .map_or_else(|| "The card".into(), |n| n.to_string_lossy().into_owned())
    }

    fn list(&self, _job: &Job) -> Result<Vec<File>, Fault> {
        let top = if self.folder {
            self.root.clone()
        } else {
            import::find_card(std::slice::from_ref(&self.root)).ok_or(Fault::Gone)?
        };
        let mut paths = Vec::new();
        import::walk(&top, &mut paths).map_err(|_| Fault::Gone)?;
        let file = |(id, path): (usize, PathBuf)| {
            let meta = std::fs::metadata(&path).ok()?;
            let relative = path.strip_prefix(&self.root).ok()?;
            let folder = relative.parent()?.iter();
            // Ceiling: the file's time, which the camera sets to when it
            // was taken; the EXIF date would need each file opened.
            let taken = meta
                .modified()
                .ok()
                .map(|t| chrono::DateTime::<chrono::Local>::from(t).naive_local());
            Some(File {
                id,
                folder: folder.map(|f| f.to_string_lossy().into_owned()).collect(),
                name: path.file_name()?.to_string_lossy().into_owned(),
                size: meta.len(),
                taken,
            })
        };
        Ok(paths.into_iter().enumerate().filter_map(file).collect())
    }

    fn small(&self, file: &File, edge: Option<u32>, _job: &Job) -> Result<Small, Fault> {
        let path = self.path(file);
        if !greycard_core::decode::is_raw_path(&path) {
            // A JPEG is its own picture; the window makes it small.
            let bytes = std::fs::read(&path).map_err(failed)?;
            return Ok(Small {
                bytes,
                orientation: 1,
            });
        }
        let edge = edge.unwrap_or(EDGE);
        let (picture, turn) = greycard_core::decode::preview_path_at_least(&path, edge)
            .map_err(failed)?
            .ok_or_else(|| failed("it has no preview"))?;
        let picture = image::DynamicImage::from(picture).thumbnail(edge, edge);
        let mut bytes = Vec::new();
        picture
            .write_to(
                &mut std::io::Cursor::new(&mut bytes),
                image::ImageFormat::Png,
            )
            .map_err(failed)?;
        Ok(Small {
            bytes,
            orientation: turn.to_exif() as u8,
        })
    }

    fn read(&self, file: &File, at: u64, length: u64, _job: &Job) -> Result<Vec<u8>, Fault> {
        let mut f = std::fs::File::open(self.path(file)).map_err(failed)?;
        f.seek(SeekFrom::Start(at)).map_err(failed)?;
        let mut bytes = Vec::new();
        f.take(length).read_to_end(&mut bytes).map_err(failed)?;
        Ok(bytes)
    }

    fn download(&self, file: &File, folder: &Path, _job: &Job) -> Result<(), Fault> {
        std::fs::copy(self.path(file), folder.join(&file.name)).map_err(failed)?;
        Ok(())
    }

    fn on_disk(&self) -> Option<&Path> {
        Some(&self.root)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_lists_its_dcim_files_by_folder_and_reads_their_bytes() {
        let root = std::env::temp_dir().join(format!("monocard-card-{}", std::process::id()));
        // remove_dir_all allowed: what a run before under this id left, if any.
        let _ = std::fs::remove_dir_all(&root);
        let folder = root.join("DCIM/101RICOH");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("R0000001.JPG"), b"0123456789").unwrap();
        std::fs::write(folder.join("._R0000001.JPG"), b"shadow").unwrap();
        std::fs::write(root.join("OTHER.JPG"), b"not under DCIM").unwrap();
        let card = Card::new(root.clone());
        let job = Job::default();
        let files = card.list(&job).unwrap();
        assert_eq!(files.len(), 1, "{files:?}");
        assert_eq!(files[0].folder, ["DCIM", "101RICOH"]);
        assert_eq!(
            (files[0].name.as_str(), files[0].size),
            ("R0000001.JPG", 10)
        );
        assert_eq!(card.read(&files[0], 2, 3, &job).unwrap(), b"234");
        assert_eq!(card.on_disk(), Some(root.as_path()));
        // A folder chosen by hand lists all that is under it.
        let folder = Card::folder(root.clone());
        let names: Vec<_> = folder
            .list(&job)
            .unwrap()
            .into_iter()
            .map(|f| f.name)
            .collect();
        assert_eq!(names.len(), 2, "{names:?}");
        assert!(names.contains(&"OTHER.JPG".to_string()));
        greycard_core::testing::remove_dir_retry(&root);
    }
}
