//! Downscaling policy for uploaded images.
//!
//! Catalog photos are uploaded straight from a phone camera: the storefront
//! was serving 18 images totalling 41.8 MB, twelve of them over 2.3 MB each.
//! On a mobile connection that simply never finishes, which reads to a
//! customer as "the photos don't load".
//!
//! The *decision* — whether to resize and to what — is pure and lives here so
//! it can be tested on the host; the actual decode/encode lives in
//! `api::upload`, which is `#[cfg(feature = "backend")]`.

/// Longest edge we keep. A storefront card renders at ~350 CSS px and a detail
/// modal at full width, so 1600 px still looks sharp on a 3x display while
/// costing roughly a tenth of a 4000 px camera original.
pub const MAX_EDGE: u32 = 1600;

/// Below this we leave the file alone. Re-encoding a small image can make it
/// *larger* (and always loses a generation of quality), so the cheap win is
/// only worth taking on files that are actually heavy.
pub const SIZE_FLOOR_BYTES: usize = 300 * 1024;

/// JPEG quality for re-encoded photos. 82 is the usual "no visible artefacts
/// on a photograph" point; below ~75 gradients start banding.
pub const JPEG_QUALITY: u8 = 82;

/// Target dimensions for an upload, or `None` to store the bytes untouched.
///
/// Returns `Some((w, h))` only when resizing would actually help: the file is
/// heavy *and* its longest edge exceeds [`MAX_EDGE`]. A heavy image that is
/// already small in pixel terms (a poorly compressed 800 px PNG, say) is left
/// alone rather than upscaled — see [`should_recompress`] for that case.
pub fn plan_downscale(width: u32, height: u32, byte_len: usize) -> Option<(u32, u32)> {
    if byte_len < SIZE_FLOOR_BYTES {
        return None;
    }
    let longest = width.max(height);
    if longest <= MAX_EDGE || longest == 0 {
        return None;
    }
    // Scale in f64 and round, so a 4032x3024 original keeps its 4:3 ratio
    // instead of drifting a pixel from integer division.
    let scale = f64::from(MAX_EDGE) / f64::from(longest);
    let w = ((f64::from(width) * scale).round() as u32).max(1);
    let h = ((f64::from(height) * scale).round() as u32).max(1);
    Some((w, h))
}

/// Whether a heavy image is worth re-encoding even at its current dimensions.
///
/// Splitting this from [`plan_downscale`] keeps the two reasons to touch a file
/// distinct: too many pixels, versus too many bytes per pixel. The second is
/// what turns a 900x900 screenshot-PNG into a 2 MB catalog photo.
pub fn should_recompress(width: u32, height: u32, byte_len: usize) -> bool {
    if byte_len < SIZE_FLOOR_BYTES {
        return false;
    }
    let pixels = u64::from(width) * u64::from(height);
    if pixels == 0 {
        return false;
    }
    // A JPEG at quality 82 lands around 0.3–0.6 bytes per pixel. Anything
    // spending over 1.0 has headroom worth reclaiming.
    (byte_len as u64) > pixels
}

/// Extensions we decode and re-encode. `gif` is excluded on purpose: it may be
/// animated, and `image`'s single-frame decode would silently drop every frame
/// but the first.
pub fn is_recompressible_ext(ext: &str) -> bool {
    matches!(ext, "jpg" | "jpeg" | "png" | "webp")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_files_are_left_alone_whatever_their_dimensions() {
        assert_eq!(plan_downscale(4000, 3000, 10 * 1024), None);
        assert!(!should_recompress(4000, 3000, 10 * 1024));
    }

    #[test]
    fn a_heavy_camera_original_is_scaled_to_the_long_edge() {
        let (w, h) = plan_downscale(4032, 3024, 2_800_000).expect("should downscale");
        assert_eq!(w.max(h), MAX_EDGE);
        assert_eq!((w, h), (1600, 1200));
    }

    #[test]
    fn aspect_ratio_survives_a_portrait_original() {
        let (w, h) = plan_downscale(3024, 4032, 2_800_000).expect("should downscale");
        assert_eq!(h, MAX_EDGE);
        assert_eq!(w, 1200);
    }

    #[test]
    fn an_image_already_within_the_long_edge_is_not_upscaled() {
        assert_eq!(plan_downscale(1200, 800, 2_000_000), None);
    }

    #[test]
    fn exactly_at_the_long_edge_is_left_alone() {
        assert_eq!(plan_downscale(MAX_EDGE, 900, 2_000_000), None);
    }

    #[test]
    fn a_heavy_but_small_image_is_still_worth_recompressing() {
        // 900x900 = 810k pixels carrying 2 MB — over a byte per pixel.
        assert!(should_recompress(900, 900, 2_000_000));
        // The same dimensions at a sane 400 KB are not.
        assert!(!should_recompress(900, 900, 400 * 1024));
    }

    #[test]
    fn degenerate_dimensions_never_panic_or_divide_by_zero() {
        assert_eq!(plan_downscale(0, 0, 5_000_000), None);
        assert!(!should_recompress(0, 0, 5_000_000));
        assert_eq!(plan_downscale(1, 100_000, 5_000_000), Some((1, 1600)));
    }

    #[test]
    fn animated_gif_is_excluded_from_recompression() {
        assert!(!is_recompressible_ext("gif"));
        assert!(!is_recompressible_ext("mp4"));
        for ext in ["jpg", "jpeg", "png", "webp"] {
            assert!(is_recompressible_ext(ext), "{ext} should be recompressible");
        }
    }
}
