mod planning;
mod registration;
mod transfer;

use super::{DownloadError, DownloadProvider};
use std::sync::{Arc, RwLock};

type Registered = Arc<dyn DownloadProvider>;

#[derive(Clone, Default)]
pub struct Registry {
    providers: Arc<RwLock<Vec<Registered>>>,
}

impl Registry {
    fn snapshot(&self) -> Result<Vec<Registered>, DownloadError> {
        Ok(self
            .providers
            .read()
            .map_err(|_| DownloadError::RegistryLock)?
            .clone())
    }
}
