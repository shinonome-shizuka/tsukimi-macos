use glib::Object;
use gtk::{
    gio,
    glib,
};

pub mod imp {
    use std::cell::Cell;

    use adw::subclass::prelude::*;
    use glib::subclass::InitializingObject;
    use gtk::{
        CompositeTemplate,
        gdk,
        glib,
        graphene,
        prelude::*,
    };

    // Object holding the state
    #[derive(CompositeTemplate, Default)]
    #[template(resource = "/moe/tsuna/tsukimi/ui/item_carousel.ui")]
    pub struct ItemCarousel {
        #[template_child]
        pub backdrop: TemplateChild<gtk::Picture>,
        #[template_child]
        pub carousel: TemplateChild<adw::Carousel>,
        #[template_child]
        pub backrevealer: TemplateChild<gtk::Revealer>,

        pub is_dark: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ItemCarousel {
        const NAME: &'static str = "ItemCarousel";
        type Type = super::ItemCarousel;
        type ParentType = adw::Bin;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for ItemCarousel {
        fn constructed(&self) {
            self.parent_constructed();

            let style_manager = adw::StyleManager::default();
            self.is_dark.set(style_manager.is_dark());

            let obj = self.obj().downgrade();
            style_manager.connect_dark_notify(move |sm| {
                if let Some(obj) = obj.upgrade() {
                    obj.imp().is_dark.set(sm.is_dark());
                    obj.queue_draw();
                }
            });
        }
    }

    impl WidgetImpl for ItemCarousel {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let obj = self.obj();
            let width = obj.width() as f32;
            let height = obj.height() as f32;
            if width <= 0.0 || height <= 0.0 || !self.backrevealer.reveals_child() {
                self.parent_snapshot(snapshot);
                return;
            }

            let artwork = gtk::Snapshot::new();
            self.parent_snapshot(&artwork);
            let Some(node) = artwork.to_node() else {
                return;
            };
            snapshot.append_node(&node);

            // Fade into a blurred copy only across the lower control area.
            let top = (height * 0.68 - 32.0).max(0.0);
            let band = graphene::Rect::new(0.0, top, width, height - top);
            let start = graphene::Point::new(0.0, top);
            let end = graphene::Point::new(0.0, height);
            snapshot.push_clip(&band);
            snapshot.push_mask(gtk::gsk::MaskMode::Alpha);
            snapshot.append_linear_gradient(
                &band,
                &start,
                &end,
                &[
                    gtk::gsk::ColorStop::new(0.0, gdk::RGBA::TRANSPARENT),
                    gtk::gsk::ColorStop::new(0.65, gdk::RGBA::WHITE),
                    gtk::gsk::ColorStop::new(1.0, gdk::RGBA::WHITE),
                ],
            );
            snapshot.pop();
            snapshot.push_blur(12.0);
            snapshot.append_node(&node);
            snapshot.pop();
            snapshot.pop();
            let tone = if self.is_dark.get() { 0.0 } else { 1.0 };
            let stop = |offset, alpha| {
                gtk::gsk::ColorStop::new(offset, gdk::RGBA::new(tone, tone, tone, alpha))
            };
            snapshot.append_linear_gradient(
                &band,
                &start,
                &end,
                &[stop(0.0, 0.0), stop(0.45, 0.52), stop(1.0, 0.82)],
            );
            snapshot.pop();
        }
    }

    impl BinImpl for ItemCarousel {}

    impl ItemCarousel {}
}

glib::wrapper! {
    pub struct ItemCarousel(ObjectSubclass<imp::ItemCarousel>)
        @extends gtk::ApplicationWindow, adw::Bin, gtk::Window, gtk::Widget ,adw::NavigationPage,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

impl Default for ItemCarousel {
    fn default() -> Self {
        Self::new()
    }
}

impl ItemCarousel {
    pub fn new() -> Self {
        Object::new()
    }
}
