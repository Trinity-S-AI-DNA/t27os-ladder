//! One-off backfill: shrink images already sitting in the media bucket.
//!
//! `/api/upload` now downscales and re-encodes on the way in, but the photos
//! uploaded before that change are still originals. A dry run against the
//! production bucket on 2026-09-21 counted 201 of them totalling 496.8 MB,
//! most over 2.3 MB each, shrinking to 91.6 MB — 5.4x. On a mobile connection
//! the storefront never finishes loading those, which is what "фотки не
//! загружаются" meant. (An earlier draft of this comment said 18 files and
//! 41.8 MB; that was a sample, not the bucket.)
//!
//! Re-encodes **in place, under the same key**, so no database row and no
//! product URL changes. Only the stored bytes and the object's Content-Type
//! differ. A `.png` key may end up holding JPEG bytes; that is fine, because
//! the browser goes by Content-Type, which this tool sets correctly.
//!
//! Every original is copied to `uploads/original/<name>` before being
//! overwritten, so the whole run is reversible.
//!
//! Usage (from a shell that already has the production S3 vars in its env —
//! never paste the secrets into a file):
//!
//! ```text
//! cargo run --features backend --bin shrink_media -- --dry-run
//! cargo run --features backend --bin shrink_media -- --apply
//! ```

// This is an operator-facing CLI, not a service: its whole output contract is
// what a human reads on stdout. The crate-wide `print_stdout` lint exists to
// keep `tracing` the only logging path in the *server*, which this is not.
#![allow(clippy::print_stdout)]

use anyhow::{anyhow, Result};
use aws_config::{BehaviorVersion, Region};
use aws_sdk_s3::{config::Credentials, primitives::ByteStream, Client};
use aws_smithy_async::rt::sleep::{SharedAsyncSleep, TokioSleep};
use woody_weed_bot::api::upload::compress_image;
use woody_weed_bot::config::Config;

/// Keys under this prefix are the backups this tool writes. Skipping them
/// keeps a second run from compressing its own safety net.
const BACKUP_PREFIX: &str = "uploads/original/";

fn content_type_for(ext: &str) -> &'static str {
    match ext {
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        _ => "image/jpeg",
    }
}

fn client_from(config: &Config) -> Result<(Client, String)> {
    let bucket = config
        .s3_bucket
        .clone()
        .ok_or_else(|| anyhow!("S3_BUCKET is not set"))?;
    let endpoint = config
        .s3_endpoint
        .as_deref()
        .ok_or_else(|| anyhow!("S3_ENDPOINT is not set"))?;
    let creds = Credentials::new(
        config.s3_access_key.as_deref().unwrap_or(""),
        config.s3_secret_key.as_deref().unwrap_or(""),
        None,
        None,
        "static",
    );
    let conf = aws_sdk_s3::config::Builder::new()
        .behavior_version(BehaviorVersion::latest())
        .sleep_impl(SharedAsyncSleep::new(TokioSleep::new()))
        .region(Region::new(
            config
                .s3_region
                .clone()
                .unwrap_or_else(|| "us-east-1".into()),
        ))
        .credentials_provider(creds)
        .endpoint_url(endpoint)
        .force_path_style(true)
        .build();
    Ok((Client::from_conf(conf), bucket))
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    let apply = std::env::args().any(|a| a == "--apply");
    if !apply {
        println!("DRY RUN — nothing is written. Re-run with --apply to commit.\n");
    }

    let config = Config::from_env()?;
    let (client, bucket) = client_from(&config)?;

    // Page through the whole prefix: ListObjectsV2 caps at 1000 keys and the
    // bucket will outgrow that long before anyone remembers this tool exists.
    let mut keys: Vec<(String, i64)> = Vec::new();
    let mut token: Option<String> = None;
    loop {
        let mut req = client.list_objects_v2().bucket(&bucket).prefix("uploads/");
        if let Some(t) = token.take() {
            req = req.continuation_token(t);
        }
        let page = req.send().await?;
        for obj in page.contents() {
            if let Some(k) = obj.key() {
                if !k.starts_with(BACKUP_PREFIX) {
                    keys.push((k.to_string(), obj.size().unwrap_or(0)));
                }
            }
        }
        match page.next_continuation_token() {
            Some(t) => token = Some(t.to_string()),
            None => break,
        }
    }
    println!("found {} objects under uploads/", keys.len());

    let (mut before, mut after, mut touched, mut skipped) = (0i64, 0i64, 0usize, 0usize);

    for (key, size) in keys {
        let ext = key.rsplit('.').next().unwrap_or("").to_lowercase();
        if !woody_weed_bot::trios::imaging::is_recompressible_ext(&ext) {
            skipped += 1;
            continue;
        }

        let obj = client.get_object().bucket(&bucket).key(&key).send().await?;
        let data = obj.body.collect().await?.into_bytes();

        let Some((shrunk, new_ext)) = compress_image(&data) else {
            skipped += 1;
            continue;
        };
        if shrunk.len() >= data.len() {
            skipped += 1;
            continue;
        }

        before += size;
        after += shrunk.len() as i64;
        touched += 1;
        println!(
            "  {key}: {} KB -> {} KB (.{new_ext})",
            size / 1024,
            shrunk.len() / 1024
        );

        if apply {
            // Back up the original FIRST. If this fails we bail out rather
            // than overwrite something we cannot restore.
            let name = key.rsplit('/').next().unwrap_or(&key);
            client
                .put_object()
                .bucket(&bucket)
                .key(format!("{BACKUP_PREFIX}{name}"))
                .body(ByteStream::from(data.clone()))
                .content_type(content_type_for(&ext))
                .send()
                .await?;
            client
                .put_object()
                .bucket(&bucket)
                .key(&key)
                .body(ByteStream::from(shrunk))
                .content_type(content_type_for(new_ext))
                .send()
                .await?;
        }
    }

    println!(
        "\n{} images {}, {} skipped: {:.1} MB -> {:.1} MB",
        touched,
        if apply { "rewritten" } else { "would shrink" },
        skipped,
        before as f64 / 1_048_576.0,
        after as f64 / 1_048_576.0,
    );
    if !apply && touched > 0 {
        println!("Re-run with --apply to write these.");
    }
    Ok(())
}
