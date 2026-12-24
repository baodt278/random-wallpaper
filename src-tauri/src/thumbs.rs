//! Ảnh thu nhỏ cho giao diện, lưu sẵn trong thư mục cache.

use crate::library::supported;
use anyhow::{bail, Context, Result};
use image::{codecs::jpeg::JpegEncoder, DynamicImage, ImageDecoder, ImageReader};
use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    io::Write,
    path::Path,
};

/// `width` chỉ nhận vài cỡ cố định để cache không phình ra.
pub fn jpeg(path: &Path, width: u32) -> Result<Vec<u8>> {
    if !supported(path) || ![320, 960].contains(&width) {
        bail!("unsupported");
    }
    let meta = fs::metadata(path)?;
    let mut hash = DefaultHasher::new();
    (path, width, meta.len(), meta.modified().ok()).hash(&mut hash);
    let dir = dirs::cache_dir()
        .context("no cache directory")?
        .join("random-wallpaper/thumbs");
    let cached = dir.join(format!("{:016x}.jpg", hash.finish()));
    if let Ok(data) = fs::read(&cached) {
        return Ok(data);
    }

    let mut decoder = ImageReader::open(path)?
        .with_guessed_format()?
        .into_decoder()?;
    // Ảnh chụp dọc bằng điện thoại chỉ ghi hướng xoay trong EXIF.
    let orientation = decoder.orientation()?;
    let mut picture = DynamicImage::from_decoder(decoder)?.thumbnail(width, width);
    picture.apply_orientation(orientation);
    let mut data = vec![];
    JpegEncoder::new_with_quality(&mut data, 85).encode_image(&picture.to_rgb8())?;

    // Không ghi được cache thì vẫn hiện ảnh.
    let _ = (|| -> Result<()> {
        fs::create_dir_all(&dir)?;
        let mut tmp = tempfile::NamedTempFile::new_in(&dir)?;
        tmp.write_all(&data)?;
        tmp.persist(&cached)?;
        Ok(())
    })();
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shrinks_and_rejects() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.png");
        image::RgbImage::new(1920, 1080).save(&file).unwrap();
        let small = image::load_from_memory(&jpeg(&file, 320).unwrap()).unwrap();
        assert_eq!((small.width(), small.height()), (320, 180));
        assert!(jpeg(&file, 5000).is_err());
        assert!(jpeg(Path::new("/etc/passwd"), 320).is_err());
    }
}
