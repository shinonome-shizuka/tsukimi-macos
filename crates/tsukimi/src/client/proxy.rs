use reqwest::{
    Client,
    Proxy,
};

pub struct ReqClient;

impl ReqClient {
    pub fn build() -> Client {
        Self::with_proxy(get_proxy_settings().as_deref()).expect("Failed to initialize client")
    }

    pub fn with_proxy(proxy: Option<&str>) -> reqwest::Result<Client> {
        let mut client_builder = reqwest::Client::builder()
            .user_agent(crate::USER_AGENT.as_str())
            .timeout(std::time::Duration::from_secs(10));

        if let Some(proxy) = proxy {
            client_builder = client_builder.proxy(Proxy::all(proxy)?);
        }

        client_builder.build()
    }
}

pub fn get_proxy_settings() -> Option<String> {
    use gtk::gio::prelude::SettingsExt;
    let configured = gtk::gio::Settings::new(crate::APP_ID).string("proxy");
    if !configured.is_empty() {
        return Some(configured.to_string());
    }
    environment_proxy()
}

pub fn environment_proxy() -> Option<String> {
    use std::env;
    env::var("http_proxy")
        .or_else(|_| env::var("https_proxy"))
        .ok()
}

pub fn normalize_proxy(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        return Some(String::new());
    }
    let address = if value.contains("://") {
        value.to_owned()
    } else {
        format!("http://{value}")
    };
    let url = url::Url::parse(&address).ok()?;
    (url.scheme() == "http"
        && url.host().is_some()
        && url.username().is_empty()
        && url.password().is_none()
        && url.path() == "/"
        && url.query().is_none()
        && url.fragment().is_none())
        .then(|| url.to_string())
}
