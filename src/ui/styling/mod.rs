pub mod css;
pub mod fonts;
pub mod icons;

const APP_LOGO_PNG: &[u8] = include_bytes!("../../../assets/icons/hyprbind.png");

/// Decode the embedded application logo into RGBA8 pixels and dimensions.
pub fn load_app_logo_rgba() -> Option<(Vec<u8>, u32, u32)> {
    let image = image::load_from_memory(APP_LOGO_PNG).ok()?.into_rgba8();
    let (width, height) = image.dimensions();
    Some((image.into_raw(), width, height))
}
