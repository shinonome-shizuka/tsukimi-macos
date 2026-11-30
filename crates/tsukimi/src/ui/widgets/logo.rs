use gtk::{
    glib,
    prelude::*,
};

use super::{
    fixed_bin::FixedBin,
    image_paintable::paintable_from_file,
};
use crate::{
    client::picture_source::PictureSource,
    utils::resolve_picture_file,
};

pub async fn load_logo(source: PictureSource, hero: &gtk::DrawingArea) -> anyhow::Result<FixedBin> {
    let file = resolve_picture_file(source).await?;
    let paintable = paintable_from_file(file, None).await?;
    let width = paintable.intrinsic_width();
    let height = paintable.intrinsic_height();
    anyhow::ensure!(width > 0 && height > 0, "Empty title artwork");
    let picture = gtk::Picture::for_paintable(&paintable);
    picture.set_content_fit(gtk::ContentFit::Contain);
    picture.add_css_class("episode-title-logo");
    let frame: FixedBin = gtk::glib::Object::builder()
        .property("child", picture)
        .build();
    let resize = move |frame: &FixedBin, hero_width: i32, hero_height: i32| {
        let hero_width = f64::from(hero_width);
        let hero_height = f64::from(hero_height);
        let max_width = (hero_width * 0.30).clamp(108.0, 360.0);
        let max_height = (hero_width * 0.12)
            .clamp(64.0, 150.0)
            .min((hero_height * 0.28).max(64.0));
        let scale = (max_width / width as f64).min(max_height / height as f64);
        frame.set_fixed_size(
            (width as f64 * scale).round().max(1.0) as i32,
            (height as f64 * scale).round().max(1.0) as i32,
        );
    };
    resize(&frame, hero.width(), hero.height());
    let handler = hero.connect_resize(glib::clone!(
        #[weak]
        frame,
        move |_, width, height| {
            resize(&frame, width, height);
        }
    ));
    let weak_hero = hero.downgrade();
    frame.add_weak_ref_notify_local(move || {
        if let Some(hero) = weak_hero.upgrade() {
            hero.disconnect(handler);
        }
    });
    Ok(frame)
}
