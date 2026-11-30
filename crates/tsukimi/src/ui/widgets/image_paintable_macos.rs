use std::io::Cursor;

use anyhow::{
    Context,
    Result,
};
use gtk::{
    gdk,
    gio,
    glib,
    prelude::*,
};

pub async fn paintable_from_file(
    file: gio::File, cancellable: Option<gio::Cancellable>,
) -> Result<gdk::Paintable> {
    let cancel = cancellable.clone();
    let (bytes, _) = gio::GioFuture::new(&file, move |file, _, send| {
        file.load_bytes_async(cancel.as_ref(), move |result| send.resolve(result));
    })
    .await?;

    if !bytes.starts_with(b"RIFF") || bytes.get(8..12) != Some(b"WEBP") {
        return Ok(gdk::Texture::from_bytes(&bytes)?.upcast());
    }

    // The macOS GTK build does not provide a WebP loader. Cache files are extensionless.
    let (pixels, width, height, alpha) = gio::spawn_blocking(move || -> Result<_> {
        const LIMIT: usize = 128 * 1024 * 1024;
        let mut decoder = image_webp::WebPDecoder::new(Cursor::new(bytes.as_ref()))?;
        decoder.set_memory_limit(LIMIT);
        let size = decoder
            .output_buffer_size()
            .filter(|n| *n <= LIMIT)
            .context("WebP image is too large")?;
        let (width, height) = decoder.dimensions();
        let mut pixels = vec![0; size];
        decoder.read_image(&mut pixels)?;
        Ok((pixels, width, height, decoder.has_alpha()))
    })
    .await
    .map_err(|_| anyhow::anyhow!("WebP decoder thread failed"))??;

    if let Some(cancel) = cancellable {
        cancel.set_error_if_cancelled()?;
    }
    let (format, channels) = if alpha {
        (gdk::MemoryFormat::R8g8b8a8, 4)
    } else {
        (gdk::MemoryFormat::R8g8b8, 3)
    };
    Ok(gdk::MemoryTexture::new(
        width as i32,
        height as i32,
        format,
        &glib::Bytes::from_owned(pixels),
        width as usize * channels,
    )
    .upcast())
}
