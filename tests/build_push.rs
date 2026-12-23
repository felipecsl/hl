use hl::docker::{build_and_push, BuildPushOptions};
use std::{env, fs, os::unix::fs::PermissionsExt};

#[tokio::test]
async fn host_push_stops_on_first_failed_tag() -> anyhow::Result<()> {
  let dir = tempfile::tempdir()?;
  let docker = dir.path().join("docker");
  fs::write(
    &docker,
    r#"#!/bin/sh
printf '%s\n' "$*" >> "$0.log"
[ "$*" != 'push example/app:branch-sha' ]
"#,
  )?;
  fs::set_permissions(&docker, fs::Permissions::from_mode(0o755))?;
  // This integration test runs in its own process.
  env::set_var("PATH", dir.path());
  let options = |platforms: &str| BuildPushOptions {
    context: dir.path().display().to_string(),
    dockerfile: None,
    git_sha: "sha".into(),
    tags: ["sha", "branch-sha", "latest"]
      .map(|t| format!("example/app:{t}"))
      .to_vec(),
    platforms: Some(platforms.into()),
    secrets: vec![],
  };
  let err = build_and_push(options("linux/amd64")).await.unwrap_err();
  assert!(err.to_string().contains("example/app:branch-sha"));
  build_and_push(options("linux/amd64,linux/arm64")).await?;
  let log = fs::read_to_string(dir.path().join("docker.log"))?;
  let mut calls = log.lines();
  assert!(calls.next().unwrap().starts_with("buildx build --load "));
  assert_eq!(calls.next(), Some("push example/app:sha"));
  assert_eq!(calls.next(), Some("push example/app:branch-sha"));
  assert!(calls.next().unwrap().starts_with("buildx build --push "));
  assert_eq!(calls.next(), None);
  Ok(())
}
