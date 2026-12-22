use super::CollectionProgress;
use crate::downloaders::DownloadProgress;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

pub(super) async fn forward(
    progress: UnboundedSender<CollectionProgress>,
    index: usize,
    total: usize,
    mut events: UnboundedReceiver<DownloadProgress>,
) {
    while let Some(event) = events.recv().await {
        let _ = progress.send(CollectionProgress::Download {
            index,
            total,
            event,
        });
    }
}
