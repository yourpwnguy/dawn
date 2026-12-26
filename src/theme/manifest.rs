//! Theme bundle manifests for the DSB-1 bundle spec.
//!
//! A bundle is a directory, not an archive. Keeping it a directory means
//! `dawn add` can validate it, users can inspect it, and the greeter can read
//! assets straight from the installed location without unpacking anything at
//! boot. The manifest is the small, strict part.
//!
//! There is one manifest shape, documented in `docs/bundle-spec.md`:
//!
//! ```toml
//! schema = 1
//! id = "midnight"
//! name = "Midnight"
//! version = "1.0.0"
//! description = "A short one-line description."
//! preview = "preview.webp"
//!
//! [engine]
//! min = "0.7.0"
//!
//! [[author]]
//! name = "Ada Grey"
//! role = "layout, palette"
//! ```
//!
//! Unknown keys are rejected so a typo does not silently become a field nobody
//! reads. Filesystem checks (config.toml, preview, assets) live in [`super::spec`],
//! which is the one validator behind both `dawn check` and `dawn add`.

use std::path::{Path, PathBuf};

use serde::Deserialize;

/// The only bundle schema this engine understands.
pub const SCHEMA_VERSION: u32 = 1;

const MAX_ID: usize = 64;
const MAX_NAME: usize = 128;
const MAX_VERSION: usize = 64;
const MAX_DESCRIPTION: usize = 512;
const MAX_AUTHORS: usize = 32;
const MAX_CREDITS: usize = 64;

/// Parsed and validated `theme.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
  pub id: String,
  pub name: String,
  pub version: String,
  pub description: String,
  /// `[engine].min`, the minimum dawn version this bundle needs.
  pub engine_min: String,
  /// Authors in display order. At least one is required by rule 7.
  pub authors: Vec<Author>,
  pub credits: Vec<Credit>,
}

/// One `[[author]]` entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Author {
  pub name: String,
  /// What this person did. Required so credit is meaningful.
  pub role: String,
  pub contact: Option<String>,
}

/// One optional `[[credit]]` entry. The format deliberately has no license
/// fields; licensing stays outside the bundle format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credit {
  pub name: String,
  /// The `for` key. Renamed in Rust because `for` is a keyword.
  pub what: String,
  pub via: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawManifest {
  schema: u32,
  id: String,
  name: String,
  version: String,
  description: String,
  preview: String,
  engine: RawEngine,
  #[serde(default)]
  author: Vec<RawAuthor>,
  #[serde(default)]
  credit: Vec<RawCredit>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEngine {
  min: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawAuthor {
  name: String,
  role: String,
  #[serde(default)]
  contact: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCredit {
  name: String,
  #[serde(rename = "for")]
  what: String,
  #[serde(default)]
  via: Option<String>,
}

impl Manifest {
  /// Reads and validates `<dir>/theme.toml`.
  pub fn load(dir: &Path) -> Result<Self, String> {
    let path = dir.join("theme.toml");
    let source = read_text(&path)?;
    let raw: RawManifest =
      toml::from_str(&source).map_err(|error| format!("{}: {error}", path.display()))?;
    Self::validate(raw, &path)
  }

  fn validate(raw: RawManifest, path: &Path) -> Result<Self, String> {
    if raw.schema != SCHEMA_VERSION {
      return Err(format!(
        "{}: unsupported bundle schema {} (this engine implements schema {SCHEMA_VERSION})",
        path.display(),
        raw.schema
      ));
    }
    if !valid_spec_id(&raw.id) {
      return Err(format!(
        "{}: bundle id {:?} must match [a-z0-9][a-z0-9_-]* and be 1-{MAX_ID} characters",
        path.display(),
        raw.id
      ));
    }
    if raw.name.trim().is_empty() || raw.name.chars().count() > MAX_NAME {
      return Err(format!(
        "{}: bundle name must be 1-{MAX_NAME} characters",
        path.display()
      ));
    }
    if raw.version.is_empty()
      || raw.version.chars().count() > MAX_VERSION
      || !valid_semver(&raw.version)
    {
      return Err(format!(
        "{}: bundle version must be semantic versioning, for example 1.0.0",
        path.display()
      ));
    }
    if raw.description.trim().is_empty() || raw.description.chars().count() > MAX_DESCRIPTION {
      return Err(format!(
        "{}: bundle description must be 1-{MAX_DESCRIPTION} characters",
        path.display()
      ));
    }
    if raw.preview != super::spec::PREVIEW_FILE {
      return Err(format!(
        "{}: preview must be {:?}",
        path.display(),
        super::spec::PREVIEW_FILE
      ));
    }
    if !valid_semver(&raw.engine.min) {
      return Err(format!(
        "{}: [engine].min must be semantic versioning, for example 0.7.0",
        path.display()
      ));
    }
    if raw.author.len() > MAX_AUTHORS {
      return Err(format!(
        "{}: at most {MAX_AUTHORS} authors are allowed",
        path.display()
      ));
    }
    if raw.credit.len() > MAX_CREDITS {
      return Err(format!(
        "{}: at most {MAX_CREDITS} credits are allowed",
        path.display()
      ));
    }
    for author in &raw.author {
      if author.name.trim().is_empty() || author.role.trim().is_empty() {
        return Err(format!(
          "{}: every [[author]] needs a non-empty name and role",
          path.display()
        ));
      }
    }
    for credit in &raw.credit {
      if credit.name.trim().is_empty() || credit.what.trim().is_empty() {
        return Err(format!(
          "{}: every [[credit]] needs a non-empty name and for",
          path.display()
        ));
      }
    }

    Ok(Self {
      id: raw.id,
      name: raw.name,
      version: raw.version,
      description: raw.description,
      engine_min: raw.engine.min,
      authors: raw
        .author
        .into_iter()
        .map(|author| Author {
          name: author.name,
          role: author.role,
          contact: author.contact,
        })
        .collect(),
      credits: raw
        .credit
        .into_iter()
        .map(|credit| Credit {
          name: credit.name,
          what: credit.what,
          via: credit.via,
        })
        .collect(),
    })
  }

  /// Absolute path to the required preview image.
  #[must_use]
  pub fn preview_path(&self, dir: &Path) -> PathBuf {
    dir.join(super::spec::PREVIEW_FILE)
  }
}

/// Bundle ids become directory names, so keep the alphabet deliberately narrow:
/// `[a-z0-9][a-z0-9_-]*`. No dots, and the first character must be
/// alphanumeric so an id can never look like a hidden directory.
#[must_use]
pub fn valid_spec_id(id: &str) -> bool {
  let mut bytes = id.bytes();
  let Some(first) = bytes.next() else {
    return false;
  };
  if id.len() > MAX_ID || !(first.is_ascii_lowercase() || first.is_ascii_digit()) {
    return false;
  }
  bytes
    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'-'))
}

/// A small semver check. We do not need ordering for anything except the
/// engine minimum, so this accepts the shape and keeps pre-release and build
/// suffixes verbatim instead of pretending to be a full semver library.
#[must_use]
pub fn valid_semver(value: &str) -> bool {
  parse_semver(value).is_some()
}

/// Parses `major.minor.patch` and ignores any `-pre` or `+build` suffix. This
/// is enough for the one comparison the bundle spec needs: does the running
/// engine meet `[engine].min`?
#[must_use]
pub fn parse_semver(value: &str) -> Option<(u64, u64, u64)> {
  let core = value.split(['-', '+']).next()?;
  let mut parts = core.split('.');
  let major = parts.next()?.parse().ok()?;
  let minor = parts.next()?.parse().ok()?;
  let patch = parts.next()?.parse().ok()?;
  if parts.next().is_some() {
    return None;
  }
  Some((major, minor, patch))
}

/// Checks a path from a manifest or config that must stay inside the bundle.
pub fn validate_relative_asset(value: &str) -> Result<(), String> {
  if value.is_empty() {
    return Err("must not be empty".to_string());
  }
  if value.starts_with('~') {
    return Err(format!("{value:?} must not use ~ inside a theme bundle"));
  }
  let path = Path::new(value);
  if path.is_absolute() {
    return Err(format!("{value:?} must be relative to the theme directory"));
  }
  for component in path.components() {
    if !matches!(
      component,
      std::path::Component::Normal(_) | std::path::Component::CurDir
    ) {
      return Err(format!("{value:?} must not contain '..' or a root prefix"));
    }
  }
  Ok(())
}

fn read_text(path: &Path) -> Result<String, String> {
  const MAX_BYTES: u64 = 64 * 1024;
  let metadata =
    std::fs::metadata(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
  if !metadata.is_file() {
    return Err(format!("{} is not a regular file", path.display()));
  }
  if metadata.len() > MAX_BYTES {
    return Err(format!(
      "{} is {} bytes, larger than the {MAX_BYTES} byte manifest limit",
      path.display(),
      metadata.len()
    ));
  }
  std::fs::read_to_string(path).map_err(|error| format!("cannot read {}: {error}", path.display()))
}

#[cfg(test)]
mod tests;
