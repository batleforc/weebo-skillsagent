use crate::config::Vendor;
use crate::config::{InstallerScope, Setup};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Skill,
    Agent,
    Mcp,
}

impl Kind {
    pub fn subdir(self) -> &'static str {
        match self {
            Kind::Skill => "skills",
            Kind::Agent => "agents",
            Kind::Mcp => "mcp",
        }
    }

    pub fn all() -> [Kind; 3] {
        [Kind::Skill, Kind::Agent, Kind::Mcp]
    }
}

#[derive(Debug, Clone)]
pub enum Item {
    Linked {
        name: String,
        kind: Kind,
        path: PathBuf,
    },
    Installer {
        name: String,
        command: String,
        update: Option<String>,
        scope: InstallerScope,
        gemini: Option<Setup>,
        antigravity: Option<Setup>,
        codex: Option<Box<Setup>>,
        /// The items repo declaring it, exported to its command as `WSKA_REPO`.
        root: PathBuf,
    },
}

impl Item {
    pub fn name(&self) -> &str {
        match self {
            Item::Linked { name, .. } | Item::Installer { name, .. } => name,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ScanError {
    #[error("reading {path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("item name `{name}` is claimed twice: {first} and {second}")]
    DuplicateName {
        name: String,
        first: String,
        second: String,
    },
    #[error("{path} is a skill and holds the skill {nested}: move its SKILL.md to {path}/index/", path = path.display(), nested = nested.display())]
    SkillInGroupRoot { path: PathBuf, nested: PathBuf },
    #[error("plugins/ holds a plugin but {path} has no `name`: create it with a `name` and an `owner`, then run `task recu`", path = path.display())]
    Marketplace { path: PathBuf },
    #[error("vendor.toml [requires] names `{name}`, which is not an item in this repo")]
    UnknownRequirement { name: String },
}

pub fn scan(repo_root: &Path, vendor: &Vendor) -> Result<BTreeMap<String, Item>, ScanError> {
    let mut out: BTreeMap<String, Item> = BTreeMap::new();

    for kind in Kind::all() {
        scan_dir(&mut out, &repo_root.join(kind.subdir()), kind, "")?;
    }

    for (name, installer) in &vendor.installers {
        insert(
            &mut out,
            Item::Installer {
                name: name.clone(),
                command: installer.command.clone(),
                update: installer.update.clone(),
                scope: installer.scope,
                gemini: installer.gemini.clone(),
                antigravity: installer.antigravity.clone(),
                codex: installer.codex.clone().map(Box::new),
                root: repo_root.to_path_buf(),
            },
            "installers",
        )?;
    }

    // A vendored Claude Code plugin is installed from this clone, through the
    // repo's own marketplace: no network, and nothing to declare by hand.
    // A hand-written [installers.<dir>] replaces the generated one, to add
    // another agent's setup or to migrate an older install.
    let plugins: Vec<_> = plugins(repo_root)?
        .into_iter()
        .filter(|(dir, _)| !vendor.installers.contains_key(dir))
        .collect();
    if !plugins.is_empty() {
        let market = marketplace_name(repo_root)?;
        for (dir, plugin) in plugins {
            insert(
                &mut out,
                Item::Installer {
                    name: dir,
                    command: format!(
                        "claude plugin marketplace add \"$WSKA_REPO\" --scope local; \
                         claude plugin install {plugin}@{market} --scope local"
                    ),
                    update: Some(format!(
                        "claude plugin marketplace update {market}; \
                         claude plugin update {plugin}@{market} --scope local"
                    )),
                    scope: InstallerScope::Project,
                    gemini: None,
                    antigravity: None,
                    codex: None,
                    root: repo_root.to_path_buf(),
                },
                "plugins",
            )?;
        }
    }

    // An external is an ordinary linked skill whose directory lives in the
    // fetch cache. The cache is inside the repo, so ownership, status, doctor
    // and the unlink pass treat it like any vendored skill.
    for (name, external) in &vendor.external {
        insert(
            &mut out,
            Item::Linked {
                name: name.clone(),
                kind: Kind::Skill,
                path: external_dir(repo_root, name).join(&external.path),
            },
            "external",
        )?;
    }

    // A [requires] key that names nothing would silently disable that item's
    // health check, so a typo must fail loudly rather than report Ok.
    for name in vendor.requires.keys() {
        if !out.contains_key(name) {
            return Err(ScanError::UnknownRequirement { name: name.clone() });
        }
    }

    Ok(out)
}

/// Links every item directory under `dir`. A skill directory holds a
/// `SKILL.md`; a real directory without one that contains skills is a group,
/// and they are named by the path joined with `-`: `weebo/good-practice` and
/// `weebo/good/practice` are both `weebo-good-practice`. A group's own skill
/// lives in its `index/` and takes the group's name (`weebo/index` is `weebo`).
fn scan_dir(
    out: &mut BTreeMap<String, Item>,
    dir: &Path,
    kind: Kind,
    prefix: &str,
) -> Result<(), ScanError> {
    let read = match std::fs::read_dir(dir) {
        Ok(r) => r,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(source) => {
            return Err(ScanError::Io {
                path: dir.to_path_buf(),
                source,
            })
        }
    };
    for entry in read {
        let entry = entry.map_err(|source| ScanError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let md = match std::fs::metadata(&path) {
            Ok(md) => md,
            // A dangling entry is junk, not a reason to fail the whole scan.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(source) => return Err(ScanError::Io { path, source }),
        };
        if !md.is_dir() {
            continue;
        }
        if kind == Kind::Skill {
            if path.join("SKILL.md").is_file() {
                if let Some(nested) = child_skill(&path) {
                    return Err(ScanError::SkillInGroupRoot { path, nested });
                }
            // Only a real directory is a group: a symlink could loop.
            } else if entry.file_type().is_ok_and(|t| t.is_dir()) {
                let before = out.len();
                scan_dir(out, &path, kind, &format!("{prefix}{name}-"))?;
                if out.len() > before {
                    continue;
                }
                // Nothing inside: still an item, so doctor reports the
                // missing SKILL.md instead of the skill silently vanishing.
            }
        }
        let name = match prefix.strip_suffix('-') {
            Some(group) if name == "index" => group.to_string(),
            _ => format!("{prefix}{name}"),
        };
        insert(out, Item::Linked { name, kind, path }, kind.subdir())?;
    }
    Ok(())
}

/// A direct subdirectory of `skill` that is itself a skill.
fn child_skill(skill: &Path) -> Option<PathBuf> {
    std::fs::read_dir(skill)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.join("SKILL.md").is_file())
}

/// The Claude Code plugins vendored under `plugins/`, sorted: each directory
/// holding a `.claude-plugin/plugin.json`, with the plugin's own name (the
/// `name` of that file, else the directory's). The directory names the item.
pub fn plugins(repo_root: &Path) -> Result<Vec<(String, String)>, ScanError> {
    let dir = repo_root.join("plugins");
    let read = match std::fs::read_dir(&dir) {
        Ok(r) => r,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => return Err(ScanError::Io { path: dir, source }),
    };
    let mut found: Vec<(String, String)> = read
        .flatten()
        .filter_map(|e| {
            let manifest =
                std::fs::read_to_string(e.path().join(".claude-plugin/plugin.json")).ok()?;
            let dir = e.file_name().to_string_lossy().to_string();
            let name = serde_json::from_str::<serde_json::Value>(&manifest)
                .ok()
                .and_then(|v| v.get("name")?.as_str().map(str::to_string))
                .unwrap_or_else(|| dir.clone());
            Some((dir, name))
        })
        .collect();
    found.sort();
    Ok(found)
}

/// The repo's marketplace file, which serves its plugins to Claude Code.
pub fn marketplace_path(repo_root: &Path) -> PathBuf {
    repo_root.join(".claude-plugin/marketplace.json")
}

fn marketplace_name(repo_root: &Path) -> Result<String, ScanError> {
    let path = marketplace_path(repo_root);
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|body| serde_json::from_str::<serde_json::Value>(&body).ok())
        .and_then(|v| v.get("name")?.as_str().map(str::to_string))
        .ok_or(ScanError::Marketplace { path })
}

/// Where an external skill's repo is cloned.
pub fn external_dir(repo_root: &Path, name: &str) -> PathBuf {
    repo_root.join(".task/wska-cache/external").join(name)
}

fn insert(out: &mut BTreeMap<String, Item>, item: Item, origin: &str) -> Result<(), ScanError> {
    let name = item.name().to_string();
    if let Some(existing) = out.get(&name) {
        let first = match existing {
            Item::Linked { kind, .. } => kind.subdir().to_string(),
            Item::Installer { .. } => "installers".to_string(),
        };
        return Err(ScanError::DuplicateName {
            name,
            first,
            second: origin.to_string(),
        });
    }
    out.insert(name, item);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Installer, Vendor};
    use std::fs;

    fn repo(dirs: &[(&str, &str)]) -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        for (kind_dir, name) in dirs {
            let p = d.path().join(kind_dir).join(name);
            fs::create_dir_all(&p).unwrap();
            fs::write(p.join("SKILL.md"), "x").unwrap();
        }
        d
    }

    fn vendor_with_installer(name: &str, scope: InstallerScope) -> Vendor {
        let mut v = Vendor::default();
        v.installers.insert(
            name.to_string(),
            Installer {
                command: "echo hi".into(),
                update: None,
                scope,
                offline: false,
                gemini: None,
                antigravity: None,
                codex: None,
            },
        );
        v
    }

    #[test]
    fn rejects_a_requires_key_that_names_no_item() {
        let d = repo(&[("skills", "real")]);
        let mut v = Vendor::default();
        v.requires
            .insert("reel".to_string(), vec!["npx".to_string()]);
        let err = scan(d.path(), &v).unwrap_err();
        assert!(
            matches!(&err, ScanError::UnknownRequirement { name } if name == "reel"),
            "got {err:?}"
        );
    }

    #[test]
    fn accepts_a_requires_key_for_an_installer() {
        let d = repo(&[]);
        let mut v = vendor_with_installer("bmad", InstallerScope::Project);
        v.requires
            .insert("bmad".to_string(), vec!["npx".to_string()]);
        assert!(scan(d.path(), &v).is_ok());
    }

    #[test]
    fn finds_skills_and_agents() {
        let d = repo(&[("skills", "ponytail"), ("agents", "committer")]);
        let got = scan(d.path(), &Vendor::default()).unwrap();
        assert!(matches!(
            got["ponytail"],
            Item::Linked {
                kind: Kind::Skill,
                ..
            }
        ));
        assert!(matches!(
            got["committer"],
            Item::Linked {
                kind: Kind::Agent,
                ..
            }
        ));
        assert_eq!(got.len(), 2);
    }

    #[test]
    fn missing_kind_directory_is_not_an_error() {
        let d = repo(&[("skills", "ponytail")]);
        let got = scan(d.path(), &Vendor::default()).unwrap();
        assert_eq!(got.len(), 1);
    }

    #[test]
    fn includes_installers_from_vendor() {
        let d = repo(&[("skills", "ponytail")]);
        let got = scan(
            d.path(),
            &vendor_with_installer("bmad", InstallerScope::Project),
        )
        .unwrap();
        match &got["bmad"] {
            Item::Installer { command, scope, .. } => {
                assert_eq!(command, "echo hi");
                assert_eq!(*scope, InstallerScope::Project);
            }
            other => panic!("expected Installer, got {other:?}"),
        }
    }

    #[test]
    fn rejects_a_name_claimed_by_two_kinds() {
        let d = repo(&[("skills", "clash"), ("agents", "clash")]);
        match scan(d.path(), &Vendor::default()).unwrap_err() {
            ScanError::DuplicateName { name, .. } => assert_eq!(name, "clash"),
            other => panic!("expected DuplicateName, got {other:?}"),
        }
    }

    #[test]
    fn rejects_an_installer_shadowing_a_skill() {
        let d = repo(&[("skills", "bmad")]);
        match scan(
            d.path(),
            &vendor_with_installer("bmad", InstallerScope::Project),
        )
        .unwrap_err()
        {
            ScanError::DuplicateName { name, .. } => assert_eq!(name, "bmad"),
            other => panic!("expected DuplicateName, got {other:?}"),
        }
    }

    fn vendor_with_external(name: &str) -> Vendor {
        let mut v = Vendor::default();
        v.external.insert(
            name.to_string(),
            crate::config::External {
                upstream: "https://example.invalid/x".into(),
                git_ref: "main".into(),
                path: "skills/x".into(),
                licence: None,
            },
        );
        v
    }

    #[test]
    fn external_is_a_linked_skill_in_the_cache() {
        let d = repo(&[]);
        let got = scan(d.path(), &vendor_with_external("rfc")).unwrap();
        match &got["rfc"] {
            Item::Linked {
                kind: Kind::Skill,
                path,
                ..
            } => assert_eq!(path, &external_dir(d.path(), "rfc").join("skills/x")),
            other => panic!("expected Linked, got {other:?}"),
        }
    }

    #[test]
    fn rejects_an_external_shadowing_a_skill() {
        let d = repo(&[("skills", "rfc")]);
        match scan(d.path(), &vendor_with_external("rfc")).unwrap_err() {
            ScanError::DuplicateName { name, .. } => assert_eq!(name, "rfc"),
            other => panic!("expected DuplicateName, got {other:?}"),
        }
    }

    #[test]
    fn ignores_files_and_dotdirs_at_the_kind_level() {
        let d = repo(&[("skills", "ponytail")]);
        fs::write(d.path().join("skills/README.md"), "x").unwrap();
        fs::create_dir(d.path().join("skills/.cache")).unwrap();
        let got = scan(d.path(), &Vendor::default()).unwrap();
        assert_eq!(got.len(), 1);
    }

    #[test]
    fn symlink_to_directory_is_included() {
        use std::os::unix::fs::symlink;

        let d = repo(&[("skills", "ponytail")]);
        let target = d.path().join("target_dir");
        fs::create_dir(&target).unwrap();
        symlink(&target, d.path().join("skills/linked")).unwrap();
        let got = scan(d.path(), &Vendor::default()).unwrap();
        assert!(matches!(
            got["linked"],
            Item::Linked {
                kind: Kind::Skill,
                ..
            }
        ));
        assert_eq!(got.len(), 2);
    }

    #[test]
    fn dangling_symlink_is_skipped() {
        use std::os::unix::fs::symlink;

        let d = repo(&[("skills", "ponytail")]);
        symlink("/nonexistent/target", d.path().join("skills/dangling")).unwrap();
        let got = scan(d.path(), &Vendor::default()).unwrap();
        assert!(!got.contains_key("dangling"));
        assert_eq!(got.len(), 1);
    }

    #[test]
    fn nested_skills_are_named_by_their_path() {
        let d = repo(&[
            ("skills", "weebo/good-practice"),
            ("skills", "weebo/api/contract"),
            ("skills", "weebo/index"),
            ("skills", "ponytail"),
        ]);
        let got = scan(d.path(), &Vendor::default()).unwrap();
        let names: Vec<&str> = got.keys().map(String::as_str).collect();
        assert_eq!(
            names,
            [
                "ponytail",
                "weebo",
                "weebo-api-contract",
                "weebo-good-practice"
            ]
        );
        match &got["weebo"] {
            Item::Linked { path, .. } => assert!(path.ends_with("skills/weebo/index")),
            other => panic!("expected Linked, got {other:?}"),
        }
    }

    #[test]
    fn rejects_the_same_name_reached_by_two_paths() {
        let d = repo(&[
            ("skills", "weebo/good-practice"),
            ("skills", "weebo/good/practice"),
        ]);
        match scan(d.path(), &Vendor::default()).unwrap_err() {
            ScanError::DuplicateName { name, .. } => assert_eq!(name, "weebo-good-practice"),
            other => panic!("expected DuplicateName, got {other:?}"),
        }
    }

    #[test]
    fn rejects_a_skill_in_the_root_of_a_group() {
        let d = repo(&[("skills", "weebo"), ("skills", "weebo/good-practice")]);
        let err = scan(d.path(), &Vendor::default()).unwrap_err();
        assert!(
            matches!(err, ScanError::SkillInGroupRoot { .. }),
            "got {err:?}"
        );
    }

    fn plugin_repo(market: Option<&str>) -> tempfile::TempDir {
        let d = repo(&[]);
        let p = d.path().join("plugins/pstack/.claude-plugin");
        fs::create_dir_all(&p).unwrap();
        fs::write(p.join("plugin.json"), "{}").unwrap();
        fs::create_dir_all(d.path().join("plugins/not-a-plugin")).unwrap();
        if let Some(body) = market {
            fs::create_dir_all(d.path().join(".claude-plugin")).unwrap();
            fs::write(marketplace_path(d.path()), body).unwrap();
        }
        d
    }

    #[test]
    fn a_vendored_plugin_is_an_installer_reading_this_clone() {
        let d = plugin_repo(Some(r#"{"name":"weebo"}"#));
        let got = scan(d.path(), &Vendor::default()).unwrap();
        assert_eq!(got.len(), 1);
        match &got["pstack"] {
            Item::Installer {
                command, update, ..
            } => {
                assert!(
                    command.contains("marketplace add \"$WSKA_REPO\""),
                    "{command}"
                );
                assert!(
                    command.contains("install pstack@weebo --scope local"),
                    "{command}"
                );
                assert!(update.as_deref().unwrap().contains("update pstack@weebo"));
            }
            other => panic!("expected Installer, got {other:?}"),
        }
    }

    #[test]
    fn a_plugin_takes_its_name_from_its_manifest_and_yields_to_an_installer() {
        let d = plugin_repo(Some(r#"{"name":"weebo"}"#));
        fs::write(
            d.path().join("plugins/pstack/.claude-plugin/plugin.json"),
            r#"{"name":"potato"}"#,
        )
        .unwrap();
        match &scan(d.path(), &Vendor::default()).unwrap()["pstack"] {
            Item::Installer { command, .. } => {
                assert!(command.contains("install potato@weebo"), "{command}")
            }
            other => panic!("expected Installer, got {other:?}"),
        }
        let got = scan(
            d.path(),
            &vendor_with_installer("pstack", InstallerScope::User),
        )
        .unwrap();
        match &got["pstack"] {
            Item::Installer { command, .. } => assert_eq!(command, "echo hi"),
            other => panic!("expected Installer, got {other:?}"),
        }
    }

    #[test]
    fn a_plugin_without_a_named_marketplace_fails_the_scan() {
        let d = plugin_repo(None);
        let err = scan(d.path(), &Vendor::default()).unwrap_err();
        assert!(matches!(err, ScanError::Marketplace { .. }), "got {err:?}");
    }
}
