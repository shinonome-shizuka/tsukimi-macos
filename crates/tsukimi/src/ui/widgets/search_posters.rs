use gtk::{
    glib,
    prelude::*,
    subclass::prelude::*,
};

use super::{
    tu_item::{
        CardOptions,
        CardShape,
    },
    tu_list_item::TuListItem,
    utils::TU_ITEM_POST_SIZE,
};
use crate::{
    client::structs::SimpleListItem,
    ui::provider::tu_item::TuItem,
};

const WIDTH: i32 = TU_ITEM_POST_SIZE.0;
const GAP: i32 = 14;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct PosterLayout;

    #[glib::object_subclass]
    impl ObjectSubclass for PosterLayout {
        const NAME: &'static str = "TsukimiSearchPosterLayout";
        type Type = super::PosterLayout;
        type ParentType = gtk::LayoutManager;
    }

    impl ObjectImpl for PosterLayout {}

    impl LayoutManagerImpl for PosterLayout {
        fn request_mode(&self, _: &gtk::Widget) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(
            &self, widget: &gtk::Widget, orientation: gtk::Orientation, for_size: i32,
        ) -> (i32, i32, i32, i32) {
            let size = match orientation {
                gtk::Orientation::Horizontal => WIDTH,
                _ => arrange(widget, for_size.max(WIDTH), false),
            };
            (size, size, -1, -1)
        }

        fn allocate(&self, widget: &gtk::Widget, width: i32, _: i32, _: i32) {
            arrange(widget, width, true);
        }
    }
}

glib::wrapper! {
    pub struct PosterLayout(ObjectSubclass<imp::PosterLayout>) @extends gtk::LayoutManager;
}

fn arrange(widget: &gtk::Widget, width: i32, allocate: bool) -> i32 {
    let columns = ((width + GAP) / (WIDTH + GAP)).max(1);
    let inset = ((width - columns * WIDTH - (columns - 1) * GAP) / 2).max(0);
    let mut bottoms = vec![0; columns as usize];
    let mut next = widget.first_child();
    while let Some(child) = next {
        next = child.next_sibling();
        if !child.should_layout() {
            continue;
        }
        let (column, bottom) = bottoms
            .iter_mut()
            .enumerate()
            .min_by_key(|(_, h)| **h)
            .unwrap();
        let height = child.measure(gtk::Orientation::Vertical, WIDTH).1;
        if allocate {
            let x = inset + column as i32 * (WIDTH + GAP);
            child.size_allocate(&gtk::Allocation::new(x, *bottom, WIDTH, height), -1);
        }
        *bottom += height + GAP;
    }
    (bottoms.into_iter().max().unwrap_or(0) - GAP).max(0)
}

pub fn append(container: &gtk::Box, data: SimpleListItem) {
    let ratio = data
        .primary_image_aspect_ratio
        .filter(|r| r.is_finite() && *r > 0.0 && *r < 1.0)
        .unwrap_or(2.0 / 3.0)
        .clamp(0.5, 0.85);
    let item = TuItem::from_simple(data);
    let card = TuListItem::default();
    card.set_card_options(CardOptions {
        shape: CardShape::Portrait,
        prefer_parent_poster: true,
        ..Default::default()
    });
    card.set_item(item.clone());
    card.imp()
        .cover_frame
        .set_fixed_size(WIDTH, (f64::from(WIDTH) / ratio).round() as i32);

    let button = gtk::Button::builder()
        .child(&card)
        .css_classes(["flat", "search-poster"])
        .build();
    button.update_property(&[gtk::accessible::Property::Label(&item.name())]);
    button.connect_clicked(move |button| item.activate(button));
    container.append(&button);
}
