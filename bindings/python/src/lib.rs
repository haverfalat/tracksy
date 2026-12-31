use ::tracksy::config::{
    ClientConfig, CollectionOverrides, EnrichOptions, LyricsInput, LyricsOptions, ResolveOptions,
    RunOptions, SearchOptions,
};
use ::tracksy::downloaders::{DownloadOptions, DownloaderConfig};
use ::tracksy::pipeline::{CollectionProgress, QueryMode};
use ::tracksy::{Item, Source};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyAny;
use pythonize::{depythonize, pythonize};
use serde::Deserialize;

fn binding_error(error: impl std::fmt::Display) -> PyErr {
    PyValueError::new_err(error.to_string())
}

fn parse<T>(value: Option<&Bound<'_, PyAny>>) -> PyResult<T>
where
    T: Default + for<'de> Deserialize<'de>,
{
    match value {
        Some(value) => depythonize(value).map_err(binding_error),
        None => Ok(T::default()),
    }
}

fn to_python<T: serde::Serialize>(py: Python<'_>, value: &T) -> PyResult<Py<PyAny>> {
    pythonize(py, value)
        .map(|value| value.unbind())
        .map_err(binding_error)
}

#[pyclass]
struct Tracksy {
    client: ::tracksy::Tracksy,
    runtime: tokio::runtime::Runtime,
}

#[pymethods]
impl Tracksy {
    #[new]
    #[pyo3(signature = (config=None))]
    fn new(config: Option<&Bound<'_, PyAny>>) -> PyResult<Self> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(binding_error)?;
        let config: ClientConfig = parse(config)?;
        let client = ::tracksy::Tracksy::from_config(config).map_err(binding_error)?;
        Ok(Self { client, runtime })
    }

    fn config(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        to_python(py, &self.client.info())
    }

    fn metadata_providers(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        to_python(py, &::tracksy::METADATA_PROVIDERS)
    }

    #[pyo3(signature = (query, options=None))]
    fn search(
        &self,
        py: Python<'_>,
        query: String,
        options: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        let options: SearchOptions = parse(options)?;
        let search = options.apply(self.client.config());
        let result = py.allow_threads(|| {
            self.runtime.block_on(self.client.search(
                &query,
                search.kind,
                search.limit,
                &search.country,
                &search.providers,
            ))
        });
        to_python(py, &result.map_err(binding_error)?)
    }

    #[pyo3(signature = (input, options=None))]
    fn resolve(
        &self,
        py: Python<'_>,
        input: String,
        options: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        let options: ResolveOptions = parse(options)?;
        let request = options.apply(&input, self.client.config());
        let result = py.allow_threads(|| self.runtime.block_on(self.client.resolve_query(&request)));
        to_python(py, &result.map_err(binding_error)?)
    }

    #[pyo3(signature = (artist, options=None))]
    fn resolve_artist(
        &self,
        py: Python<'_>,
        artist: String,
        options: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        let options: ResolveOptions = parse(options)?;
        let mut request = options.apply(&artist, self.client.config());
        request.mode = QueryMode::Artist;
        let result = py.allow_threads(|| self.runtime.block_on(self.client.resolve_query(&request)));
        to_python(py, &result.map_err(binding_error)?)
    }

    #[pyo3(signature = (url, max_tracks=None))]
    fn resolve_link(
        &self,
        py: Python<'_>,
        url: String,
        max_tracks: Option<usize>,
    ) -> PyResult<Py<PyAny>> {
        let result =
            py.allow_threads(|| self.runtime.block_on(self.client.resolve_link(&url, max_tracks)));
        to_python(py, &result.map_err(binding_error)?)
    }

    #[pyo3(signature = (track, options=None))]
    fn enrich_track(
        &self,
        py: Python<'_>,
        track: &Bound<'_, PyAny>,
        options: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        let track: Item = depythonize(track).map_err(binding_error)?;
        let options: EnrichOptions = parse(options)?;
        let base = self.client.config();
        let country = options.country.unwrap_or_else(|| base.country.clone());
        let providers = options
            .providers
            .unwrap_or_else(|| base.effective_providers());
        let result = py.allow_threads(|| {
            self.runtime.block_on(
                self.client
                    .enrich_track_with_providers(track, &country, &providers),
            )
        });
        to_python(py, &result.map_err(binding_error)?)
    }

    fn deduplicate(&self, py: Python<'_>, items: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        let items: Vec<Item> = depythonize(items).map_err(binding_error)?;
        to_python(py, &::tracksy::deduplicate(items))
    }

    fn lyrics_providers(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        to_python(py, &::tracksy::lyrics::ALL_PROVIDERS)
    }

    #[pyo3(signature = (input, options=None))]
    fn lyrics(
        &self,
        py: Python<'_>,
        input: &Bound<'_, PyAny>,
        options: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        let input: LyricsInput = depythonize(input).map_err(binding_error)?;
        let options: LyricsOptions = parse(options)?;
        let query = input.into_query();
        let lyrics = py.allow_threads(|| {
            self.runtime
                .block_on(self.client.try_lyrics(&query, options.providers.as_deref()))
        });
        to_python(py, &lyrics.map_err(binding_error)?)
    }

    #[pyo3(signature = (track, options=None))]
    fn download(
        &self,
        py: Python<'_>,
        track: &Bound<'_, PyAny>,
        options: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        let track: Item = depythonize(track).map_err(binding_error)?;
        let options: DownloadOptions = match options {
            Some(value) => depythonize(value).map_err(binding_error)?,
            None => self.client.config().download.clone(),
        };
        let result = py.allow_threads(|| self.runtime.block_on(self.client.download(&track, &options)));
        to_python(py, &result.map_err(binding_error)?)
    }

    #[pyo3(signature = (source, options=None))]
    fn download_source(
        &self,
        py: Python<'_>,
        source: &Bound<'_, PyAny>,
        options: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        let source: Source = depythonize(source).map_err(binding_error)?;
        let options: DownloadOptions = match options {
            Some(value) => depythonize(value).map_err(binding_error)?,
            None => self.client.config().download.clone(),
        };
        let result = py.allow_threads(|| {
            self.runtime
                .block_on(self.client.download_source(&source, &options))
        });
        to_python(py, &result.map_err(binding_error)?)
    }

    #[pyo3(signature = (track, options=None))]
    fn stream(
        &self,
        py: Python<'_>,
        track: &Bound<'_, PyAny>,
        options: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        let track: Item = depythonize(track).map_err(binding_error)?;
        let options: DownloadOptions = match options {
            Some(value) => depythonize(value).map_err(binding_error)?,
            None => self.client.config().download.clone(),
        };
        let result = py.allow_threads(|| self.runtime.block_on(self.client.stream(&track, &options)));
        to_python(py, &result.map_err(binding_error)?)
    }

    #[pyo3(signature = (source, options=None))]
    fn stream_source(
        &self,
        py: Python<'_>,
        source: &Bound<'_, PyAny>,
        options: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        let source: Source = depythonize(source).map_err(binding_error)?;
        let options: DownloadOptions = match options {
            Some(value) => depythonize(value).map_err(binding_error)?,
            None => self.client.config().download.clone(),
        };
        let result = py.allow_threads(|| {
            self.runtime
                .block_on(self.client.stream_source(&source, &options))
        });
        to_python(py, &result.map_err(binding_error)?)
    }

    #[pyo3(signature = (track, options=None))]
    fn download_candidates(
        &self,
        py: Python<'_>,
        track: &Bound<'_, PyAny>,
        options: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        let track: Item = depythonize(track).map_err(binding_error)?;
        let options: DownloadOptions = match options {
            Some(value) => depythonize(value).map_err(binding_error)?,
            None => self.client.config().download.clone(),
        };
        let candidates = self
            .client
            .download_candidates(&track, &options)
            .map_err(binding_error)?;
        to_python(py, &candidates)
    }

    #[pyo3(signature = (tracks, collection, options=None, progress=None))]
    fn download_collection(
        &self,
        py: Python<'_>,
        tracks: &Bound<'_, PyAny>,
        collection: bool,
        options: Option<&Bound<'_, PyAny>>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        let tracks: Vec<Item> = depythonize(tracks).map_err(binding_error)?;
        let overrides: CollectionOverrides = parse(options)?;
        let mut options = overrides.apply(self.client.config());
        let (sender, receiver) = tokio::sync::mpsc::unbounded_channel();
        options.progress = Some(sender);
        let task = progress.map(|callback| {
            self.runtime
                .spawn(async move { forward_task(callback, receiver).await })
        });
        let summary = py.allow_threads(|| {
            self.runtime.block_on(async {
                let summary = self
                    .client
                    .download_collection(tracks, collection, &options)
                    .await;
                drop(options);
                if let Some(task) = task {
                    let _ = task.await;
                }
                summary
            })
        });
        to_python(py, &summary)
    }

    #[pyo3(signature = (input, options=None, progress=None))]
    fn run(
        &self,
        py: Python<'_>,
        input: String,
        options: Option<&Bound<'_, PyAny>>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        let options: RunOptions = parse(options)?;
        let mut request = options.apply(&input, self.client.config());
        let (sender, receiver) = tokio::sync::mpsc::unbounded_channel();
        request.options.progress = Some(sender);
        let task = progress.map(|callback| {
            self.runtime
                .spawn(async move { forward_task(callback, receiver).await })
        });
        let result = py.allow_threads(|| {
            self.runtime.block_on(async {
                let result = self.client.run(&request).await;
                drop(request);
                if let Some(task) = task {
                    let _ = task.await;
                }
                result
            })
        });
        to_python(py, &result.map_err(binding_error)?)
    }

    fn register_downloader(&self, config: &Bound<'_, PyAny>) -> PyResult<()> {
        let config: DownloaderConfig = depythonize(config).map_err(binding_error)?;
        self.client
            .register_downloader(config)
            .map_err(binding_error)
    }

    fn downloaders(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let config = self.client.downloaders().map_err(binding_error)?;
        to_python(py, &config)
    }
}

async fn forward_task(
    callback: Py<PyAny>,
    mut receiver: tokio::sync::mpsc::UnboundedReceiver<CollectionProgress>,
) {
    while let Some(event) = receiver.recv().await {
        Python::with_gil(|py| {
            if let Ok(value) = pythonize(py, &event) {
                let _ = callback.call1(py, (value,));
            }
        });
    }
}

#[pymodule]
fn tracksy(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Tracksy>()?;
    Ok(())
}
