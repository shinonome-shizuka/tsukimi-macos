use glib::Object;
use gtk::{
    gio,
    glib,
    prelude::*,
    subclass::prelude::*,
    template_callbacks,
};

use adw::prelude::*;

use crate::{
    client::{
        error::UserFacingError,
        jellyfin_client::JELLYFIN_CLIENT,
        structs::*,
    },
    ui::provider::tu_item::TuItem,
    utils::{
        spawn,
        spawn_tokio,
    },
};

use super::{
    filter_panel::FilterPanelDialog,
    utils::GlobalToast,
};

mod imp {

    use std::cell::{
        Cell,
        OnceCell,
        RefCell,
    };

    use glib::subclass::InitializingObject;
    use gtk::{
        CompositeTemplate,
        glib,
        subclass::prelude::*,
    };

    use crate::{
        ui::widgets::{
            filter_panel::FilterPanelDialog,
            search_posters::PosterLayout,
        },
        utils::spawn,
    };

    // Object holding the state
    #[derive(CompositeTemplate, Default)]
    #[template(resource = "/moe/tsuna/tsukimi/ui/search.ui")]
    pub struct SearchPage {
        #[template_child]
        pub searchentry: TemplateChild<gtk::SearchEntry>,
        #[template_child]
        pub searchscrolled: TemplateChild<gtk::ScrolledWindow>,
        #[template_child]
        pub posters: TemplateChild<gtk::Box>,
        #[template_child]
        pub page_spinner: TemplateChild<adw::Spinner>,
        pub generation: Cell<u64>,
        pub loaded: Cell<u32>,
        pub has_more: Cell<bool>,
        pub query: RefCell<String>,
        #[template_child]
        pub recommend_group: TemplateChild<gtk::ListBox>,
        #[template_child]
        pub movie: TemplateChild<adw::SwitchRow>,
        #[template_child]
        pub series: TemplateChild<adw::SwitchRow>,
        #[template_child]
        pub boxset: TemplateChild<adw::SwitchRow>,
        #[template_child]
        pub person: TemplateChild<adw::SwitchRow>,
        #[template_child]
        pub music: TemplateChild<adw::SwitchRow>,
        #[template_child]
        pub audio: TemplateChild<adw::SwitchRow>,
        #[template_child]
        pub video: TemplateChild<adw::SwitchRow>,
        #[template_child]
        pub episode: TemplateChild<adw::SwitchRow>,
        #[template_child]
        pub stack: TemplateChild<gtk::Stack>,

        #[template_child]
        pub filter: TemplateChild<gtk::Button>,

        pub filter_panel: OnceCell<FilterPanelDialog>,
        pub selection: gtk::SingleSelection,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for SearchPage {
        const NAME: &'static str = "SearchPage";
        type Type = super::SearchPage;
        type ParentType = adw::NavigationPage;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            klass.bind_template_instance_callbacks();
        }

        fn instance_init(obj: &InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for SearchPage {
        fn constructed(&self) {
            let obj = self.obj();
            self.parent_constructed();
            use gtk::prelude::*;
            self.posters
                .set_layout_manager(Some(glib::Object::new::<PosterLayout>()));
            self.searchscrolled.connect_edge_reached(glib::clone!(
                #[weak]
                obj,
                move |_, edge| {
                    if edge == gtk::PositionType::Bottom {
                        spawn(glib::clone!(
                            #[weak]
                            obj,
                            async move { obj.load_next_page().await }
                        ));
                    }
                }
            ));
            obj.update();
        }
    }

    impl WidgetImpl for SearchPage {}

    impl WindowImpl for SearchPage {}

    impl ApplicationWindowImpl for SearchPage {}

    impl adw::subclass::navigation_page::NavigationPageImpl for SearchPage {}
}

glib::wrapper! {
    pub struct SearchPage(ObjectSubclass<imp::SearchPage>)
        @extends gtk::ApplicationWindow, gtk::Window, gtk::Widget ,adw::NavigationPage,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

impl Default for SearchPage {
    fn default() -> Self {
        Self::new()
    }
}

#[template_callbacks]
impl SearchPage {
    pub fn new() -> Self {
        Object::builder().build()
    }

    pub fn update(&self) {
        spawn(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            async move {
                obj.setup_recommend().await;
            }
        ));
    }

    pub async fn setup_recommend(&self) {
        let recommend =
            match spawn_tokio(async { JELLYFIN_CLIENT.get_search_recommend().await }).await {
                Ok(list) => list,
                Err(e) => {
                    self.toast(e.to_user_facing());
                    List::default()
                }
            };

        let imp = self.imp();
        imp.recommend_group.remove_all();

        for item in recommend.items {
            let action_row = adw::ActionRow::builder()
                .use_markup(false)
                .subtitle_lines(2)
                .activatable(true)
                .build();

            action_row.set_title(&item.name);
            action_row.set_subtitle(
                &item
                    .overview
                    .to_owned()
                    .unwrap_or_else(|| gettextrs::gettext("No overview"))
                    .replace("\n", " "),
            );

            let icon = gtk::Image::new();

            if item.item_type == "Movie" {
                icon.set_icon_name(Some("display-projector-symbolic"));
            } else {
                icon.set_icon_name(Some("video-reel-symbolic"));
            }

            action_row.add_prefix(&icon);

            action_row.connect_activated(glib::clone!(
                #[weak(rename_to = obj)]
                self,
                move |_| {
                    let tu_item = TuItem::from_simple(item.to_owned());
                    tu_item.activate(&obj);
                }
            ));

            imp.recommend_group.append(&action_row);
        }

        if imp.generation.get() == 0 {
            imp.stack.set_visible_child_name("recommend");
        }
    }

    #[template_callback]
    async fn on_search_activate(&self) {
        let imp = self.imp();

        let generation = imp.generation.get() + 1;
        imp.generation.set(generation);
        imp.query.replace(imp.searchentry.text().to_string());
        imp.has_more.set(false);
        imp.page_spinner.set_visible(false);
        imp.stack.set_visible_child_name("loading");
        let results = self.get_search_results(0).await.unwrap_or_default();
        if imp.generation.get() != generation {
            return;
        }
        while let Some(child) = imp.posters.first_child() {
            imp.posters.remove(&child);
        }
        imp.loaded.set(0);
        imp.searchscrolled.vadjustment().set_value(0.0);
        if results.items.is_empty() {
            imp.stack.set_visible_child_name("fallback");
        } else {
            self.append_page(results);
            imp.stack.set_visible_child_name("result");
        }
    }

    fn append_page(&self, results: List) {
        let imp = self.imp();
        let count = results.items.len() as u32;
        imp.loaded.set(imp.loaded.get() + count);
        imp.has_more
            .set(count > 0 && imp.loaded.get() < results.total_record_count);
        for item in results.items {
            super::search_posters::append(&imp.posters, item);
        }
    }

    async fn load_next_page(&self) {
        let imp = self.imp();
        if !imp.has_more.get()
            || imp.page_spinner.is_visible()
            || imp.searchentry.text().as_str() != imp.query.borrow().as_str()
        {
            return;
        }
        let generation = imp.generation.get();
        imp.page_spinner.set_visible(true);
        let results = self.get_search_results(imp.loaded.get()).await;
        if generation == imp.generation.get() {
            if let Some(results) = results {
                self.append_page(results);
            }
            imp.page_spinner.set_visible(false);
        }
    }

    async fn get_search_results(&self, n_items: u32) -> Option<List> {
        let imp = self.imp();

        let search_content = imp.searchentry.text().to_string();
        if search_content.len() < 2 {
            return None;
        }
        let search_filter = {
            let mut filter = Vec::new();
            if imp.movie.is_active() {
                filter.push("Movie");
            }
            if imp.series.is_active() {
                filter.push("Series");
            }
            if imp.boxset.is_active() {
                filter.push("BoxSet");
            }
            if imp.person.is_active() {
                filter.push("Person");
            }
            if imp.music.is_active() {
                filter.push("MusicAlbum");
            }
            if imp.audio.is_active() {
                filter.push("Audio");
            }
            if imp.video.is_active() {
                filter.push("Video");
            }
            if imp.episode.is_active() {
                filter.push("Episode");
            }
            if filter.is_empty() {
                return None;
            }
            filter
        };
        let filters_list = imp
            .filter_panel
            .get()
            .map(|f| f.filters_list())
            .unwrap_or_default();

        if !filters_list.is_empty() {
            imp.filter.add_css_class("accent");
        } else {
            imp.filter.remove_css_class("accent");
        }

        match spawn_tokio(async move {
            JELLYFIN_CLIENT
                .search(
                    &search_content,
                    &search_filter,
                    &n_items.to_string(),
                    &filters_list,
                )
                .await
        })
        .await
        {
            Ok(list) => Some(list),
            Err(e) => {
                self.toast(e.to_user_facing());
                None
            }
        }
    }

    #[template_callback]
    fn filter_panel_cb(&self, _btn: &gtk::Button) {
        let panel = self.imp().filter_panel.get_or_init(|| {
            let dialog = FilterPanelDialog::new();
            dialog.connect_applied(glib::clone!(
                #[weak(rename_to = obj)]
                self,
                #[weak]
                dialog,
                move |_| {
                    dialog.close();
                    obj.on_filter_applied();
                }
            ));
            dialog
        });
        panel.present(Some(self));
    }

    pub fn on_filter_applied(&self) {
        spawn(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            async move {
                obj.on_search_activate().await;
            }
        ));
    }
}
