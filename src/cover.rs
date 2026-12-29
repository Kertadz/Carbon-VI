//! Presentation-only album art for the 512 × 1024 phone texture.
use windows::Graphics::Imaging::{
    BitmapAlphaMode, BitmapBounds, BitmapDecoder, BitmapEncoder, BitmapInterpolationMode,
    BitmapPixelFormat, BitmapTransform, ColorManagementMode, ExifOrientationMode,
};
use windows::Storage::Streams::{DataReader, DataWriter, InMemoryRandomAccessStream};

const SIDE: u32 = 432;
const RADIUS: u32 = 26;

pub(crate) fn prepare(bytes: &[u8], screen: bool) -> Option<(Vec<u8>,[u8;3])> {
    let stream = InMemoryRandomAccessStream::new().ok()?;
    let writer = DataWriter::CreateDataWriter(&stream).ok()?;
    writer.WriteBytes(bytes).ok()?;
    writer.StoreAsync().ok()?.join().ok()?;
    writer.DetachStream().ok()?;
    stream.Seek(0).ok()?;
    let decoder = BitmapDecoder::CreateAsync(&stream).ok()?.join().ok()?;
    let w = decoder.PixelWidth().ok()?;
    let h = decoder.PixelHeight().ok()?;
    if w.min(h) == 0 || w.max(h) > 4096 || w.max(h) > w.min(h) * 4 {
        return None;
    }
    let side = SIDE;
    let short = w.min(h);
    let sw = (w * side + short / 2) / short;
    let sh = (h * side + short / 2) / short;
    let transform = BitmapTransform::new().ok()?;
    transform.SetScaledWidth(sw).ok()?;
    transform.SetScaledHeight(sh).ok()?;
    transform
        .SetInterpolationMode(BitmapInterpolationMode::Fant)
        .ok()?;
    transform
        .SetBounds(BitmapBounds {
            X: (sw - side) / 2,
            Y: (sh - side) / 2,
            Width: side,
            Height: side,
        })
        .ok()?;
    let pixels = decoder
        .GetPixelDataTransformedAsync(
            BitmapPixelFormat::Rgba8,
            BitmapAlphaMode::Straight,
            &transform,
            ExifOrientationMode::IgnoreExifOrientation,
            ColorManagementMode::ColorManageToSRgb,
        )
        .ok()?
        .join()
        .ok()?
        .DetachPixelData()
        .ok()?;
    if pixels.len() != (side * side * 4) as usize {
        return None;
    }
    let mut pixels = pixels.to_vec();
    // Prefer chromatic midtones. Never let a white border dominate the glass.
    let mut total = 0u64;
    let mut sums = [0u64;3];
    for rgb in pixels.chunks_exact(4).step_by(101) {
        let span = rgb[..3].iter().max()? - rgb[..3].iter().min()?;
        let weight = (1 + u64::from(span)) * u64::from(rgb[3]);
        total += weight;
        for i in 0..3 { sums[i] += weight * u64::from(rgb[i]); }
    }
    let tint = sums.map(|v| (v / total.max(1)) as u8);
    if !screen { linearize_rgb(&mut pixels); }
    Some((rounded_png(pixels)?,tint))
}

fn linearize_rgb(pixels: &mut [u8]) {
    let table = std::array::from_fn::<_, 256, _>(|channel| {
        let value = channel as f32 / 255.0;
        let linear = if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        };
        (linear * 255.0).round() as u8
    });
    for pixel in pixels.chunks_exact_mut(4) {
        for channel in &mut pixel[..3] {
            *channel = table[*channel as usize];
        }
    }
}

fn rounded_png(mut pixels: Vec<u8>) -> Option<Vec<u8>> {
    for y in 0..RADIUS {
        for x in 0..RADIUS {
            let dx = RADIUS as f32 - x as f32 - 0.5;
            let dy = RADIUS as f32 - y as f32 - 0.5;
            let coverage = (RADIUS as f32 + 0.5 - dx.hypot(dy)).clamp(0.0, 1.0);
            for row in [y, SIDE - y - 1] {
                for column in [x, SIDE - x - 1] {
                    let alpha = &mut pixels[((row * SIDE + column) * 4 + 3) as usize];
                    *alpha = (*alpha as f32 * coverage).round() as u8;
                }
            }
        }
    }
    let stream = InMemoryRandomAccessStream::new().ok()?;
    let encoder = BitmapEncoder::CreateAsync(BitmapEncoder::PngEncoderId().ok()?, &stream)
        .ok()?
        .join()
        .ok()?;
    encoder
        .SetPixelData(
            BitmapPixelFormat::Rgba8,
            BitmapAlphaMode::Straight,
            SIDE,
            SIDE,
            96.0,
            96.0,
            &pixels,
        )
        .ok()?;
    encoder.FlushAsync().ok()?.join().ok()?;
    let size = u32::try_from(stream.Size().ok()?).ok()?;
    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0).ok()?).ok()?;
    let count = reader.LoadAsync(size).ok()?.join().ok()?;
    if count != size {
        return None;
    }
    let mut bytes = vec![0; count as usize];
    reader.ReadBytes(&mut bytes).ok()?;
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glass_converts_srgb_without_changing_alpha() {
        let mut pixels = [18, 32, 49, 255, 29, 185, 84, 125];
        linearize_rgb(&mut pixels);
        assert_eq!(pixels, [2, 4, 8, 255, 3, 124, 23, 125]);
    }

    #[test]
    fn cover_render_encodes_rounded_art() {
        use windows::Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED};
        let init = unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_ok();
        let source = include_bytes!("../scripts/carbon_vi/icon.png");
        let (png, tint) = prepare(source, false).unwrap();
        assert_ne!(tint, [0;3]);
        let (screen, same) = prepare(source,true).unwrap();
        assert_eq!(tint,same);
        assert_ne!(png,screen);
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&png[16..24], &[0, 0, 1, 176, 0, 0, 1, 176]);
        assert!(prepare(&png,false).is_some());
        if init {
            unsafe { RoUninitialize() };
        }
    }
}
