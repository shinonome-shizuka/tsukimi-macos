use gettextrs::gettext;
use glib::Object;
use gtk::{
    gio,
    glib,
    prelude::*,
    subclass::prelude::*,
};

use super::utils::GlobalToast;
use crate::{
    client::{
        error::UserFacingError,
        jellyfin_client::JELLYFIN_CLIENT,
        structs::*,
    },
    fraction,
    fraction_reset,
    utils::{
        spawn,
        spawn_tokio,
    },
};
mod imp {
    use glib::subclass::InitializingObject;
    use gtk::{
        CompositeTemplate,
        glib,
        subclass::prelude::*,
    };

    use crate::ui::widgets::hortu_scrolled::HortuScrolled;

    // Object holding the state
    #[derive(CompositeTemplate, Default)]
    #[template(resource = "/moe/tsuna/tsukimi/ui/liked.ui")]
    pub struct LikedPage {
        pub generation: std::cell::Cell<u64>,
        #[template_child]
        pub moviehortu: TemplateChild<HortuScrolled>,
        #[template_child]
        pub serieshortu: TemplateChild<HortuScrolled>,
        #[template_child]
        pub episodehortu: TemplateChild<HortuScrolled>,
        #[template_child]
        pub peoplehortu: TemplateChild<HortuScrolled>,
        #[template_child]
        pub albumhortu: TemplateChild<HortuScrolled>,
        #[template_child]
        pub boxsethortu: TemplateChild<HortuScrolled>,
        #[template_child]
        pub tvhortu: TemplateChild<HortuScrolled>,
        #[template_child]
        pub stack: TemplateChild<gtk::Stack>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for LikedPage {
        const NAME: &'static str = "LikedPage";
        type Type = super::LikedPage;
        type ParentType = adw::NavigationPage;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for LikedPage {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            obj.setup_sections();
        }
    }

    impl WidgetImpl for LikedPage {
        fn map(&self) {
            self.parent_map();
            self.obj().update();
        }
    }

    impl WindowImpl for LikedPage {}

    impl ApplicationWindowImpl for LikedPage {}

    impl adw::subclass::navigation_page::NavigationPageImpl for LikedPage {}
}

glib::wrapper! {
    pub struct LikedPage(ObjectSubclass<imp::LikedPage>)
        @extends gtk::ApplicationWindow, gtk::Window, gtk::Widget ,adw::NavigationPage,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

impl Default for LikedPage {
    fn default() -> Self {
        Self::new()
    }
}

impl LikedPage {
    pub fn new() -> Self {
        Object::builder().build()
    }

    pub fn update(&self) {
        let generation = self.imp().generation.get().wrapping_add(1);
        self.imp().generation.set(generation);
        spawn(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            async move {
                obj.set_lists(generation).await;
            }
        ));
    }

    fn sections(&self) -> [(&'static str, super::hortu_scrolled::HortuScrolled); 7] {
        let imp = self.imp();
        [
            ("Movie", imp.moviehortu.get()),
            ("Series", imp.serieshortu.get()),
            ("Episode", imp.episodehortu.get()),
            ("People", imp.peoplehortu.get()),
            ("MusicAlbum", imp.albumhortu.get()),
            ("BoxSet", imp.boxsethortu.get()),
            ("TvChannel", imp.tvhortu.get()),
        ]
    }

    async fn set_lists(&self, generation: u64) {
        fraction_reset!(self);
        for (kind, section) in self.sections() {
            if self.imp().generation.get() != generation {
                return;
            }
            let result = spawn_tokio(async move {
                JELLYFIN_CLIENT
                    .get_favourite(kind, 0, 12, "SortName", "Ascending", &Default::default())
                    .await
            })
            .await;
            if self.imp().generation.get() != generation {
                return;
            }
            match result {
                Ok(list) => self.apply_section(&section, list.items),
                Err(error) => self.toast(error.to_user_facing()),
            }
        }
        self.ensure_items();
        fraction!(self);
    }

    fn apply_section(
        &self, section: &super::hortu_scrolled::HortuScrolled, items: Vec<SimpleListItem>,
    ) {
        let populated = !items.is_empty();
        section.set_items(items);
        section.set_visible(populated);
        self.ensure_items();
    }

    fn ensure_items(&self) {
        let imp = self.imp();
        if !imp.moviehortu.is_visible()
            && !imp.serieshortu.is_visible()
            && !imp.episodehortu.is_visible()
            && !imp.peoplehortu.is_visible()
            && !imp.albumhortu.is_visible()
            && !imp.boxsethortu.is_visible()
            && !imp.tvhortu.is_visible()
        {
            imp.stack.set_visible_child_name("fallback");
        } else {
            imp.stack.set_visible_child_name("favourite");
        }
    }

    fn setup_sections(&self) {
        for (types, hortu) in self.sections() {
            hortu.set_visible(false);
            hortu.set_title(format!("{} {}", gettext("Favourite"), gettext(types)));
            let type_ = types.to_owned();
            hortu.connect_morebutton(glib::clone!(
                #[weak(rename_to = obj)]
                self,
                move |_| {
                    let tag = format!("{} {}", "Favourite", type_);
                    let page = crate::ui::widgets::single_grid::SingleGrid::new();
                    let type_clone1 = type_.to_owned();
                    let type_clone2 = type_.to_owned();
                    page.connect_sort_changed_tokio(move |sort_by, sort_order, filters_list| {
                        let type_clone1 = type_clone1.to_owned();
                        async move {
                            JELLYFIN_CLIENT
                                .get_favourite(
                                    &type_clone1,
                                    0,
                                    50,
                                    &sort_by,
                                    &sort_order,
                                    &filters_list,
                                )
                                .await
                        }
                    });
                    page.connect_end_edge_overshot_tokio(
                        move |sort_by, sort_order, n_items, filters_list| {
                            let type_clone2 = type_clone2.to_owned();
                            async move {
                                JELLYFIN_CLIENT
                                    .get_favourite(
                                        &type_clone2,
                                        n_items,
                                        50,
                                        &sort_by,
                                        &sort_order,
                                        &filters_list,
                                    )
                                    .await
                            }
                        },
                    );
                    push_page_with_tag(&obj, page, &tag, &tag);
                }
            ));
        }
    }
}
