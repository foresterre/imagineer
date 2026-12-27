use crate::errors::SicImageEngineError;
use crate::operations::ImageOperation;
use crate::wrapper::image_path::ImageFromPath;
use rayon::iter::{IndexedParallelIterator, IntoParallelRefMutIterator, ParallelIterator};
use sic_core::image::{DynamicImage, GenericImageView, imageops};
use sic_core::{SicImage, image};
use std::convert::TryFrom;

pub struct Tile<'image> {
    path: &'image ImageFromPath,
}

impl<'image> Tile<'image> {
    pub fn new(path: &'image ImageFromPath) -> Self {
        Self { path }
    }
}

impl ImageOperation for Tile<'_> {
    fn apply_to_frame(&self, image: &mut DynamicImage) -> Result<(), SicImageEngineError> {
        let tile = DynamicImage::try_from(self.path.open_image()?)?;
        ensure_not_empty(&tile)?;
        imageops::tile(image, &tile);

        Ok(())
    }

    fn apply_operation(&self, image: &mut SicImage) -> Result<(), SicImageEngineError> {
        match image {
            SicImage::Static(image) => self.apply_to_frame(image),
            SicImage::Animated(image) => tile_animated_image(image.frames_mut(), self.path),
        }
    }
}

fn tile_animated_image(
    frames: &mut [image::Frame],
    path: &ImageFromPath,
) -> Result<(), SicImageEngineError> {
    match path.open_image()? {
        SicImage::Static(tile) => {
            ensure_not_empty(&tile)?;
            frames.par_iter_mut().for_each(|frame| {
                imageops::tile(frame.buffer_mut(), &tile);
            });
        }
        SicImage::Animated(other) => {
            let tiles = other.frames();
            tiles
                .iter()
                .try_for_each(|tile| ensure_not_empty(tile.buffer()))?;
            frames.par_iter_mut().zip(tiles).for_each(|(frame, tile)| {
                imageops::tile(frame.buffer_mut(), tile.buffer());
            });
        }
    }

    Ok(())
}

// `imageops::tile` panics when the tile has no width or height
fn ensure_not_empty<I: GenericImageView>(tile: &I) -> Result<(), SicImageEngineError> {
    let (width, height) = tile.dimensions();

    if width == 0 || height == 0 {
        Err(SicImageEngineError::TileEmptyImage(width, height))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sic_core::image::{Rgba, RgbaImage};

    #[test]
    fn empty_tile_is_rejected() {
        assert!(matches!(
            ensure_not_empty(&RgbaImage::new(0, 3)),
            Err(SicImageEngineError::TileEmptyImage(0, 3))
        ));
        assert!(matches!(
            ensure_not_empty(&RgbaImage::new(3, 0)),
            Err(SicImageEngineError::TileEmptyImage(3, 0))
        ));
        assert!(ensure_not_empty(&RgbaImage::from_pixel(1, 1, Rgba([0, 0, 0, 0]))).is_ok());
    }
}
