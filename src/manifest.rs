use fips_services_protocol::service::Service;
use serde::Deserialize;
use std::error::Error;
use std::fs;
use std::path::Path;

#[derive(Deserialize)]
pub(crate) struct ServiceManifest {
    pub(crate) services: Vec<Service>,
}

impl ServiceManifest {
    pub(crate) fn load(path: &Path) -> Result<Self, Box<dyn Error>> {
        let yaml = fs::read_to_string(path)
            .map_err(|e| format!("Could not read {}: {e}", path.display()))?;

        Self::parse(&yaml).map_err(|e| format!("Invalid manifest {}: {e}", path.display()).into())
    }

    fn parse(yaml: &str) -> Result<Self, serde_saphyr::Error> {
        serde_saphyr::from_str(yaml)
    }
}
