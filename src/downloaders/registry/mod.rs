mod planning;
mod registration;
mod transfer;

use super::{DownloadError, DownloadProvider};
use std::sync::{Arc, RwLock};

type Registered = Arc<dyn DownloadProvider>;

#[derive(Clone, Default)]
pub struct Registry {
    providers: Arc<RwLock<Vec<Registered>>>,
    pub(crate) priority: Vec<crate::SourcePlatform>,
}

impl Registry {
    fn snapshot(&self) -> Result<Vec<Registered>, DownloadError> {
        Ok(self
            .providers
            .read()
            .map_err(|_| DownloadError::RegistryLock)?
            .clone())
    }

    pub(super) fn priority_rank(&self, platform: crate::SourcePlatform) -> usize {
        self.priority
            .iter()
            .position(|p| *p == platform)
            .unwrap_or(usize::MAX)
    }
}
