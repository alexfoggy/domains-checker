use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Ahrefs {
    #[env("AHREFS_API_KEY")]
    pub api_key: Option<String>,
    #[env("AHREFS_API_URL", default = "https://api.ahrefs.com/v3/site-explorer/domain-rating")]
    pub api_url: String,
}

#[derive(Debug, Clone, Section)]
pub struct Hunter {
    #[env("HUNTER_API_KEY")]
    pub api_key: Option<String>,
    #[env("HUNTER_IO_BASE_URL", default = "https://api.hunter.io")]
    pub base_url: String,
    #[env("HUNTER_IO_LEADS_LIST_ID")]
    pub leads_list_id: Option<i64>,
}

#[derive(Debug, Clone, Section)]
pub struct Namecheap {
    #[env("NAMECHEAP_API_URL", default = "https://api.namecheap.com/xml.response")]
    pub api_url: String,
    #[env("NAMECHEAP_API_USER")]
    pub api_user: Option<String>,
    #[env("NAMECHEAP_API_KEY")]
    pub api_key: Option<String>,
    #[env("NAMECHEAP_USERNAME")]
    pub username: Option<String>,
    #[env("NAMECHEAP_CLIENT_IP")]
    pub client_ip: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct RapidApi {
    #[env("RAPIDAPI_KEY")]
    pub api_key: Option<String>,
    #[env(
        "RAPIDAPI_API_URL",
        default = "https://zozor54-whois-lookup-v1.p.rapidapi.com/nslookup"
    )]
    pub api_url: String,
}
