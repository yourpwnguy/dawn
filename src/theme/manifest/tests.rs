use super::{
  Manifest, SCHEMA_VERSION, parse_semver, valid_semver, valid_spec_id, validate_relative_asset,
};

fn manifest(source: &str) -> Result<Manifest, String> {
  let raw = toml::from_str(source).map_err(|error| error.to_string())?;
  Manifest::validate(raw, std::path::Path::new("theme.toml"))
}

const VALID: &str = r#"
schema = 1
id = "midnight"
name = "Midnight"
version = "1.0.0"
description = "A dark bundle."
preview = "preview.webp"

[engine]
min = "0.7.0"

[[author]]
name = "Ada Grey"
role = "layout"

[[credit]]
name = "Ilya"
for = "Illustration"
via = "https://example.com"
"#;

#[test]
fn dsb1_manifest_parses_with_every_required_field() {
  let manifest = manifest(VALID).expect("valid DSB-1 manifest");
  assert_eq!(SCHEMA_VERSION, 1);
  assert_eq!(manifest.id, "midnight");
  assert_eq!(manifest.version, "1.0.0");
  assert_eq!(manifest.engine_min, "0.7.0");
  assert_eq!(manifest.authors.len(), 1);
  assert_eq!(manifest.credits.len(), 1);
}

#[test]
fn old_revisions_and_legacy_shapes_are_rejected() {
  let nested = manifest(
    r#"
[spec]
revision = 2
[bundle]
id = "x"
name = "X"
"#,
  );
  assert!(nested.is_err(), "{nested:?}");

  let wrong = manifest(
    r#"
schema = 2
id = "x"
name = "X"
version = "1.0.0"
description = "X"
preview = "preview.webp"
[engine]
min = "0.7.0"
"#,
  )
  .expect_err("schema 2 must fail");
  assert!(wrong.contains("unsupported bundle schema 2"), "{wrong}");

  let missing = manifest(
    r#"
id = "x"
name = "X"
version = "1.0.0"
description = "X"
preview = "preview.webp"
[engine]
min = "0.7.0"
"#,
  )
  .expect_err("missing schema must fail");
  assert!(missing.contains("schema"), "{missing}");
}

#[test]
fn bad_ids_are_rejected() {
  assert!(valid_spec_id("midnight-2"));
  assert!(valid_spec_id("2fast"));
  assert!(!valid_spec_id(""));
  assert!(!valid_spec_id(".hidden"));
  assert!(!valid_spec_id("../escape"));
  assert!(!valid_spec_id("with.dot"));
  assert!(!valid_spec_id("-leading"));
  assert!(!valid_spec_id("Upper"));
}

#[test]
fn semver_shape_is_checked_without_ordering() {
  assert!(valid_semver("1.0.0"));
  assert!(valid_semver("0.5.0-rc.1"));
  assert!(valid_semver("1.2.3+build.7"));
  assert_eq!(parse_semver("0.7.0-rc.1"), Some((0, 7, 0)));
  assert!(!valid_semver("1.0"));
  assert!(!valid_semver("one.two.three"));
  assert!(!valid_semver("1.2.3.4"));
}

#[test]
fn assets_must_stay_relative() {
  assert!(validate_relative_asset("assets/rule.png").is_ok());
  assert!(validate_relative_asset("/etc/passwd").is_err());
  assert!(validate_relative_asset("../escape.png").is_err());
  assert!(validate_relative_asset("~/rule.png").is_err());
}

#[test]
fn unknown_manifest_keys_are_rejected() {
  let source = format!("{VALID}\ntypo = true\n");
  assert!(manifest(&source).is_err());
}

#[test]
fn required_metadata_is_validated() {
  let missing_engine = VALID.replace("[engine]\nmin = \"0.7.0\"\n", "");
  assert!(manifest(&missing_engine).is_err());

  let bad_preview = VALID.replace("preview.webp", "assets/other.png");
  let error = manifest(&bad_preview).expect_err("preview name must be fixed");
  assert!(error.contains("preview"), "{error}");

  let empty_role = VALID.replace("role = \"layout\"", "role = \"\"");
  let error = manifest(&empty_role).expect_err("empty role must fail");
  assert!(error.contains("name and role"), "{error}");
}
