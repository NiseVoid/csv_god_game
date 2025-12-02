use serde::Deserialize;
use std::marker::PhantomData;

use bevy::{
    asset::{AssetLoader, LoadContext, io::Reader},
    prelude::*,
    tasks::futures_lite::StreamExt,
};

pub struct CsvPlugin<A: CsvRecord> {
    path: &'static str,
    phantom: PhantomData<A>,
}

impl<A: CsvRecord> CsvPlugin<A> {
    pub fn new(path: &'static str) -> Self {
        Self {
            path,
            phantom: PhantomData,
        }
    }
}

impl<A: CsvRecord> Plugin for CsvPlugin<A> {
    fn build(&self, app: &mut App) {
        app.init_asset::<A>()
            .init_asset::<CsvFile<A>>()
            .init_asset_loader::<CsvLoader<A>>();
    }

    fn finish(&self, app: &mut App) {
        let handle: Handle<CsvFile<A>> = app.world_mut().resource::<AssetServer>().load(self.path);
        std::mem::forget(handle);
    }
}

pub trait CsvRecord: Asset + for<'a> Deserialize<'a> {
    fn label(&self) -> String;
}

struct CsvLoader<A: CsvRecord>(PhantomData<A>);

impl<A: CsvRecord> Default for CsvLoader<A> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

#[derive(Asset, TypePath)]
#[allow(unused)]
pub struct CsvFile<A: CsvRecord>(pub Vec<Handle<A>>);

impl<A: CsvRecord> AssetLoader for CsvLoader<A> {
    type Asset = CsvFile<A>;
    type Settings = ();
    type Error = BevyError;

    // Required method
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        load_context: &mut LoadContext<'_>,
    ) -> Result<Self::Asset, Self::Error> {
        let mut reader = csv_async::AsyncDeserializer::from_reader(reader);
        let mut records = reader.deserialize::<A>();
        let mut handles = Vec::new();
        while let Some(record) = records.next().await {
            let context = load_context.begin_labeled_asset();
            let record = record?;
            let label = record.label();
            let handle = load_context.add_loaded_labeled_asset(label, context.finish(record));
            handles.push(handle);
        }
        Ok(CsvFile(handles))
    }

    fn extensions(&self) -> &[&str] {
        &[".csv"]
    }
}
