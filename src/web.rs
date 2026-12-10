use std::path::PathBuf;

use futures::StreamExt as _;
use indicatif::MultiProgress;
use reqwest::Client;
use serde::de::DeserializeOwned;
use tokio::{fs::File, io::AsyncWriteExt as _};

use crate::util;

#[derive(Debug, Clone)]
pub struct Http {
	pub cli: reqwest::Client,
	mp: indicatif::MultiProgress,
	next_dest: Option<PathBuf>,
}

impl Http {
	pub fn new() -> Self {
		Self {
			cli: Client::new(),
			mp: MultiProgress::default(),
			next_dest: None,
		}
	}

	pub fn to(&self, path: impl Into<PathBuf>) -> Self {
		let mut http = self.clone();
		http.next_dest = Some(path.into());
		http
	}

	pub async fn get(&self, url: impl AsRef<str>, msg: impl ToString) -> anyhow::Result<String> {
		let bytes = self.get_bytes(url, msg);

		Ok(String::from_utf8(bytes.await?)?)
	}

	pub async fn get_bytes(&self, url: impl AsRef<str>, msg: impl ToString) -> anyhow::Result<Vec<u8>> {
		let url = url.as_ref();

		log::trace!("GET {url}");

		let resp = self.cli.get(url).send().await?.error_for_status()?;

		log::trace!("{} {url} ({} bytes)", resp.status(), resp.content_length().unwrap_or(0));

		let total = resp.content_length().unwrap_or(0);
		let pb = util::pb(&self.mp, total);

		let mut f = if let Some(dest) = self.next_dest.clone() {
			Some(File::create(dest).await?)
		} else {
			None
		};

		let mut stream = resp.bytes_stream();
		let mut data: Vec<u8> = vec![];

		while let Some(Ok(item)) = stream.next().await {
			if let Some(f) = f.as_mut() {
				f.write_all(&item).await?;
			}

			data.extend(&item);

			pb.inc(item.len() as u64);
		}

		pb.finish_with_message(msg.to_string());

		Ok(data)
	}

	pub async fn json<T: DeserializeOwned>(&self, url: impl AsRef<str>, msg: impl ToString) -> anyhow::Result<T> {
		let bytes = self.get_bytes(url, msg).await?;

		Ok(serde_json::from_slice(&bytes)?)
	}

	pub async fn json_cached<T: DeserializeOwned>(
		&self,
		url: impl AsRef<str>,
		msg: impl ToString,
	) -> anyhow::Result<T> {
		if let Some(ref dest) = self.next_dest
			&& dest.is_file()
		{
			log::trace!("cache hit: {}", dest.display());
			let bytes = tokio::fs::read(dest).await?;

			Ok(serde_json::from_slice::<T>(&bytes)?)
		} else {
			log::trace!("cache miss: {}", url.as_ref());
			self.json(url, msg).await
		}
	}

	pub async fn xml<T: DeserializeOwned>(&self, url: impl AsRef<str>, msg: impl ToString) -> anyhow::Result<T> {
		let bytes = self.get(url, msg).await?;

		Ok(serde_xml_rs::from_str(&bytes)?)
	}
}
