use gtk::{gdk, gio, prelude::*};

pub async fn paintable_from_file(
    file: gio::File, cancellable: Option<gio::Cancellable>,
) -> anyhow::Result<gdk::Paintable> {
    let result = gio::GioFuture::new(&file, move |file, _, send| {
        file.load_bytes_async(cancellable.as_ref(), move |result| send.resolve(result));
    }).await?;
    Ok(gdk::Texture::from_bytes(&result.0)?.upcast())
}
