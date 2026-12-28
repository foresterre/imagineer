use crate::errors::SicImageEngineError;
use crate::operations::ImageOperation;
use sic_core::{image::DynamicImage, imageproc};

pub struct Threshold;

impl Threshold {
    pub fn new() -> Self {
        Self {}
    }
}

impl ImageOperation for Threshold {
    fn apply_to_frame(&self, image: &mut DynamicImage) -> Result<(), SicImageEngineError> {
        *image = threshold_image(image);

        Ok(())
    }
}

fn threshold_image(img: &mut DynamicImage) -> DynamicImage {
    let gray_image = img.to_luma8();
    let best_threshold = imageproc::contrast::otsu_level(&gray_image);
    let out = imageproc::contrast::threshold(
        &gray_image,
        best_threshold,
        imageproc::contrast::ThresholdType::Binary,
    );
    DynamicImage::ImageLuma8(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sic_core::image::GrayImage;

    #[test]
    fn threshold_produces_binary_pixels() {
        let gray = GrayImage::from_raw(4, 1, vec![20, 20, 200, 200]).unwrap();
        let mut image = DynamicImage::ImageLuma8(gray);
        Threshold::new().apply_to_frame(&mut image).unwrap();
        assert_eq!(image.to_luma8().into_raw(), vec![0, 0, 255, 255]);
    }
}
