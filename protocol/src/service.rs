use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Transport {
    Tcp,
    Udp,
}

#[derive(Deserialize)]
pub struct Service {
    pub name: String,
    pub service_type: String,
    pub transport: Transport,
    pub port: u16,
    pub scheme: Option<String>,
    pub path: Option<String>,
}
