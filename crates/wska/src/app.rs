use crate::apply::{apply, Applied, ApplyError};
use crate::cli::{Agent, Scope};
use crate::selection::{Selection, SelectionError};
use crate::{config, item, plan, profile, target};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Config(#[from] config::ConfigError),
    #[error(transparent)]
    Scan(#[from] item::ScanError),
    #[error(transparent)]
    Profile(#[from] profile::ProfileError),
    #[error(transparent)]
    Target(#[from] target::TargetError),
    #[error(transparent)]
    Apply(#[from] ApplyError),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Refused(String),
    #[error(transparent)]
    Sync(#[from] crate::sync::SyncError),
    #[error(transparent)]
    Selection(#[from] SelectionError),
}

#[derive(Debug)]
pub struct UpdateResult {
    pub applied: Option<Applied>,
    pub pulls: Vec<(PathBuf, target::PullResult)>,
}

/// Every items repo a target draws from, the primary one then the clones its
/// wska.toml names, merged into one item and profile namespace.
struct Registry {
    /// Each repo's root and vendor.toml, primary first.
    repos: Vec<(PathBuf, config::Vendor)>,
    profiles: config::Profiles,
    items: BTreeMap<String, item::Item>,
    requires: BTreeMap<String, Vec<String>>,
    /// Where a link must point to count as wska's.
    owned: Vec<PathBuf>,
}

fn registry(
    repo_root: &Path,
    extra: &[String],
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<Registry, AppError> {
    // Canonicalize once, up front: item paths and the ownership comparison
    // base must share a prefix or nothing ever classifies as already-correct.
    let primary = target::repo_root(repo_root)?;
    let mut roots = vec![primary.clone()];
    for url in extra {
        roots.push(target::extra_root(url, env)?);
    }
    let mut reg = Registry {
        repos: Vec::new(),
        profiles: config::Profiles::default(),
        items: BTreeMap::new(),
        requires: BTreeMap::new(),
        owned: std::iter::once(primary)
            .chain(target::repos_dir(env)?)
            .collect(),
    };
    for root in roots {
        let cfg = config::load_profiles(&root.join("profiles.toml"))?;
        let vendor = config::load_vendor(&root.join("vendor.toml"))?;
        let clash = |what: &str, name: &str| {
            AppError::Refused(format!(
                "{what} `{name}` in {} is already defined by another items repo",
                root.display()
            ))
        };
        for (name, it) in item::scan(&root, &vendor)? {
            if reg.items.insert(name.clone(), it).is_some() {
                return Err(clash("item", &name));
            }
        }
        for (name, p) in cfg.profiles {
            if reg.profiles.profiles.insert(name.clone(), p).is_some() {
                return Err(clash("profile", &name));
            }
        }
        reg.requires.extend(vendor.requires.clone());
        reg.repos.push((root, vendor));
    }
    Ok(reg)
}

fn recorded_repos(target_dir: &Path) -> Result<Vec<String>, AppError> {
    Ok(Selection::load(target_dir)?
        .map(|s| s.repos)
        .unwrap_or_default())
}

/// Link `selection`, or the one recorded in the target when it is empty, and
/// record what was applied so a bare `install`/`update` can re-apply it.
#[expect(
    clippy::too_many_arguments,
    reason = "flat CLI options; a struct would only rename them"
)]
pub fn install(
    repo_root: &Path,
    selection: &Selection,
    scope: Scope,
    agent: Agent,
    dry_run: bool,
    run_installers: bool,
    cwd: &Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<Applied, AppError> {
    install_with(
        repo_root,
        selection,
        scope,
        agent,
        dry_run,
        plan::Installers::install_if(run_installers),
        cwd,
        env,
    )
}

/// `install`, with installers run as `installers` says: `update` runs their
/// update commands instead.
#[expect(
    clippy::too_many_arguments,
    reason = "flat CLI options; a struct would only rename them"
)]
fn install_with(
    repo_root: &Path,
    selection: &Selection,
    scope: Scope,
    agent: Agent,
    dry_run: bool,
    installers: plan::Installers,
    cwd: &Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<Applied, AppError> {
    let target_dir = target::resolve(scope, agent, cwd, env)?;
    let recorded = Selection::load(&target_dir)?;
    // Repos are a registry, not a choice: naming profiles anew keeps them.
    let selection = if selection.is_empty() {
        recorded
            .filter(|s| !s.is_empty())
            .ok_or_else(|| SelectionError::Missing(target_dir.join(crate::selection::FILE)))?
            .merged(selection)
    } else {
        Selection {
            repository: recorded.as_ref().and_then(|s| s.repository.clone()),
            agents: recorded
                .as_ref()
                .map(|s| s.agents.clone())
                .unwrap_or_default(),
            repos: recorded.map(|s| s.repos).unwrap_or_default(),
            ..Selection::default()
        }
        .merged(selection)
    };
    apply_selection(
        repo_root, &selection, scope, agent, dry_run, installers, cwd, env,
    )
}

/// Link exactly `selection` — empty means unlink everything wska owns there —
/// and record it in the target's wska.toml.
#[expect(
    clippy::too_many_arguments,
    reason = "flat CLI options; a struct would only rename them"
)]
fn apply_selection(
    repo_root: &Path,
    selection: &Selection,
    scope: Scope,
    agent: Agent,
    dry_run: bool,
    installers: plan::Installers,
    cwd: &Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<Applied, AppError> {
    let reg = registry(repo_root, &selection.repos, env)?;
    let target_dir = target::resolve(scope, agent, cwd, env)?;
    let wanted = profile::resolve(
        &reg.profiles,
        &selection.profiles,
        &selection.items,
        &reg.items,
    )?;

    // Externals must be on disk before planning, or their links classify as
    // pointing at nothing. Clone-if-missing keeps a second install a no-op.
    if !dry_run {
        for (root, vendor) in &reg.repos {
            let cache = root.join(".task/wska-cache/external");
            for (name, ext) in &vendor.external {
                if wanted.contains(name) && crate::sync::fetch_external(name, ext, &cache, false)? {
                    println!("fetch  {name}: {}", ext.upstream);
                }
            }
        }
    }

    let built = plan::build(
        &reg.items,
        &wanted,
        &target_dir,
        &reg.owned,
        scope,
        agent,
        installers,
    )?;
    if let Err(e) = built.validate() {
        for refusal in &built.refusals {
            eprintln!("refuse {}: {}", refusal.path.display(), refusal.reason);
        }
        return Err(AppError::Refused(e.to_string()));
    }
    // Advisory, never blocking: a skill whose tool is absent is still
    // readable, and the tool may be installed later. Computed here rather
    // than inside plan::build so the planner needs no PATH resolver.
    let path_var = env("PATH").unwrap_or_default();
    let has = |tool: &str| crate::doctor::resolves_in(&path_var, tool);
    let mut warnings = Vec::new();
    for name in &wanted {
        let missing = crate::doctor::unsatisfied(
            reg.requires.get(name).map(Vec::as_slice).unwrap_or(&[]),
            &has,
        );
        if !missing.is_empty() {
            warnings.push(format!("{name}: missing {}", missing.join(", ")));
        }
    }
    for warning in &warnings {
        eprintln!("warn   {warning}");
    }

    let mut applied = apply(&built, dry_run)?;
    applied.warnings = warnings;
    if !dry_run {
        selection.save(&target_dir)?;
        // Advisory like the tool warnings: the links are in place already, and
        // a .gitignore wska cannot update must not report the install failed.
        if scope == Scope::Project {
            let root = target::repo_root(cwd)?;
            let dir = target::project_dir(agent);
            match crate::gitignore::sync(&root, dir, &target_dir, &reg.owned) {
                Ok(true) => println!("ignore {}", root.join(".gitignore").display()),
                Ok(false) => {}
                Err(e) => {
                    let warning = format!(".gitignore not updated: {e}");
                    eprintln!("warn   {warning}");
                    applied.warnings.push(warning);
                }
            }
        }
    }
    Ok(applied)
}

/// Install the target's recorded selection plus `extra`, so adding one item
/// does not mean re-typing everything already there.
#[expect(
    clippy::too_many_arguments,
    reason = "flat CLI options; a struct would only rename them"
)]
pub fn add(
    repo_root: &Path,
    extra: &Selection,
    scope: Scope,
    agent: Agent,
    dry_run: bool,
    run_installers: bool,
    cwd: &Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<Applied, AppError> {
    if extra.is_empty() && extra.repos.is_empty() {
        return Err(AppError::Refused(
            "nothing to add: pass --profile, --item or --repo".into(),
        ));
    }
    let recorded = Selection::load(&target::resolve(scope, agent, cwd, env)?)?.unwrap_or_default();
    install(
        repo_root,
        &recorded.merged(extra),
        scope,
        agent,
        dry_run,
        run_installers,
        cwd,
        env,
    )
}

/// Install the target's recorded selection minus `gone`. Every name must be
/// recorded: an item that only comes through a recorded profile would stay
/// linked, so that is refused rather than silently doing nothing.
#[expect(
    clippy::too_many_arguments,
    reason = "flat CLI options; a struct would only rename them"
)]
pub fn remove(
    repo_root: &Path,
    gone: &Selection,
    scope: Scope,
    agent: Agent,
    dry_run: bool,
    run_installers: bool,
    cwd: &Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<Applied, AppError> {
    if gone.is_empty() && gone.repos.is_empty() {
        return Err(AppError::Refused(
            "nothing to remove: pass --profile, --item or --repo".into(),
        ));
    }
    let target_dir = target::resolve(scope, agent, cwd, env)?;
    let recorded = Selection::load(&target_dir)?
        .ok_or_else(|| SelectionError::Missing(target_dir.join(crate::selection::FILE)))?;
    let absent: Vec<String> = gone
        .profiles
        .iter()
        .filter(|n| !recorded.profiles.contains(n))
        .map(|n| format!("profile `{n}`"))
        .chain(
            gone.items
                .iter()
                .filter(|n| !recorded.items.contains(n))
                .map(|n| format!("item `{n}`")),
        )
        .chain(
            gone.repos
                .iter()
                .filter(|n| !recorded.repos.contains(n))
                .map(|n| format!("repo `{n}`")),
        )
        .collect();
    if !absent.is_empty() {
        return Err(AppError::Refused(format!(
            "not recorded in {}: {} (an item that comes from a profile can only go with that profile)",
            target_dir.join(crate::selection::FILE).display(),
            absent.join(", ")
        )));
    }
    let kept = Selection {
        repository: recorded.repository.clone(),
        agents: recorded.agents.clone(),
        profiles: recorded
            .profiles
            .iter()
            .filter(|n| !gone.profiles.contains(n))
            .cloned()
            .collect(),
        items: recorded
            .items
            .iter()
            .filter(|n| !gone.items.contains(n))
            .cloned()
            .collect(),
        repos: recorded
            .repos
            .iter()
            .filter(|n| !gone.repos.contains(n))
            .cloned()
            .collect(),
    };
    apply_selection(
        repo_root,
        &kept,
        scope,
        agent,
        dry_run,
        plan::Installers::install_if(run_installers),
        cwd,
        env,
    )
}

/// Pull the items repos, then re-link `selection`, or the target's recorded one
/// if `selection` is empty. Links are symlinks into the repo, so the pull
/// alone refreshes linked items; the re-install picks up items newly added to
/// a profile, and installers (their `update` command when they declare one).
/// With nothing given and nothing recorded, it
/// only pulls.
pub fn update(
    repo_root: &Path,
    selection: &Selection,
    scope: Scope,
    agent: Agent,
    run_installers: bool,
    cwd: &Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<UpdateResult, AppError> {
    let mut pulls = vec![(repo_root.to_path_buf(), target::pull(repo_root)?)];
    let recorded = Selection::load(&target::resolve(scope, agent, cwd, env)?)?;
    for url in recorded
        .iter()
        .flat_map(|s| &s.repos)
        .chain(&selection.repos)
    {
        let root = target::extra_root(url, env)?;
        pulls.push((root.clone(), target::pull(&root)?));
    }
    if selection.is_empty() && recorded.is_none() {
        return Ok(UpdateResult {
            applied: None,
            pulls,
        });
    }
    install_with(
        repo_root,
        selection,
        scope,
        agent,
        false,
        if run_installers {
            plan::Installers::Update
        } else {
            plan::Installers::Skip
        },
        cwd,
        env,
    )
    .map(|applied| UpdateResult {
        applied: Some(applied),
        pulls,
    })
}

/// Whether each item in the repos can actually work here: its declared tools
/// resolve on PATH, and (for skills) its SKILL.md is usable. The target only
/// says which extra repos to check; whether a link is in place is what
/// `status` answers.
pub fn doctor(
    repo_root: &Path,
    scope: Scope,
    agent: Agent,
    cwd: &Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<Vec<crate::doctor::Row>, AppError> {
    let target_dir = target::resolve(scope, agent, cwd, env)?;
    let reg = registry(repo_root, &recorded_repos(&target_dir)?, env)?;

    let path_var = env("PATH").unwrap_or_default();
    let has = |tool: &str| crate::doctor::resolves_in(&path_var, tool);
    Ok(crate::doctor::collect(&reg.items, &reg.requires, &has))
}

pub fn status(
    repo_root: &Path,
    scope: Scope,
    agent: Agent,
    cwd: &Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<Vec<crate::status::Row>, AppError> {
    let target_dir = target::resolve(scope, agent, cwd, env)?;
    let reg = registry(repo_root, &recorded_repos(&target_dir)?, env)?;
    Ok(crate::status::collect(&reg.items, &target_dir, &reg.owned)?)
}

/// Rows under a header, printed with every column but the last padded.
#[derive(Debug, PartialEq, Eq)]
pub struct Table {
    pub headers: Vec<&'static str>,
    pub rows: Vec<Vec<String>>,
}

impl std::fmt::Display for Table {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let headers: Vec<String> = self.headers.iter().map(|h| h.to_string()).collect();
        let lines: Vec<&Vec<String>> = std::iter::once(&headers).chain(&self.rows).collect();
        let last = headers.len().saturating_sub(1);
        let widths: Vec<usize> = (0..last)
            .map(|c| {
                lines
                    .iter()
                    .map(|l| l.get(c).map_or(0, String::len))
                    .max()
                    .unwrap_or(0)
            })
            .collect();
        for line in lines {
            for (c, width) in widths.iter().enumerate() {
                write!(f, "{:<width$}  ", line.get(c).map_or("", String::as_str))?;
            }
            writeln!(f, "{}", line.get(last).map_or("", String::as_str))?;
        }
        Ok(())
    }
}

/// The catalogue page of the items repo at `repo_root` (see [`crate::catalog`]).
pub fn catalog(repo_root: &Path) -> Result<String, AppError> {
    let root = target::repo_root(repo_root)?;
    let profiles = config::load_profiles(&root.join("profiles.toml"))?;
    let vendor = config::load_vendor(&root.join("vendor.toml"))?;
    let items = item::scan(&root, &vendor)?;
    Ok(crate::catalog::Catalog {
        root: &root,
        items: &items,
        profiles: &profiles,
        vendor: &vendor,
    }
    .to_string())
}

/// The repo's marketplace.json with one entry per vendored plugin: entries
/// under `./plugins/` are rebuilt from the tree, every other key and entry
/// (a mod kept elsewhere) is left as it is.
pub fn marketplace(repo_root: &Path) -> Result<String, AppError> {
    let root = target::repo_root(repo_root)?;
    let path = item::marketplace_path(&root);
    let invalid = |why: &str| AppError::Refused(format!("{}: {why}", path.display()));
    let body = std::fs::read_to_string(&path).map_err(|e| invalid(&e.to_string()))?;
    let mut doc: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| invalid(&e.to_string()))?;
    let obj = doc
        .as_object_mut()
        .ok_or_else(|| invalid("not a JSON object"))?;
    let slot = obj
        .entry("plugins")
        .or_insert_with(|| serde_json::Value::Array(Vec::new()));
    let plugins = slot
        .as_array_mut()
        .ok_or_else(|| invalid("`plugins` is not a list"))?;
    let vendored = |p: &serde_json::Value| {
        p.get("source")
            .and_then(|s| s.as_str())
            .is_some_and(|s| s.starts_with("./plugins/"))
    };
    plugins.retain(|p| !vendored(p));
    for (dir, name) in item::plugins(&root)? {
        plugins.push(serde_json::json!({ "name": name, "source": format!("./plugins/{dir}") }));
    }
    let mut out = serde_json::to_string_pretty(&doc).map_err(|e| invalid(&e.to_string()))?;
    out.push('\n');
    Ok(out)
}

/// One item of a `resolve`, as another tool needs it to load the item itself.
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct Resolved {
    pub name: String,
    /// `skill`, `agent`, `mcp`, `plugin` (a vendored Claude Code plugin) or
    /// `installer`.
    pub kind: &'static str,
    /// The item's directory, absolute. `None` for an installer that is not a
    /// vendored plugin: what it installs lives wherever its command puts it.
    pub path: Option<PathBuf>,
    /// A skill's `description` frontmatter.
    pub description: Option<String>,
    /// Tools `vendor.toml` says the item needs and PATH does not have.
    pub missing: Vec<String>,
}

/// What `selection` resolves to, without touching any target: no link, no
/// wska.toml, no .gitignore, no installer. Externals are fetched into the
/// items repo's cache when absent, so every returned path exists.
pub fn resolve(
    repo_root: &Path,
    selection: &Selection,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<Vec<Resolved>, AppError> {
    if selection.is_empty() {
        return Err(AppError::Refused(
            "nothing to resolve: pass --profile or --item".into(),
        ));
    }
    let reg = registry(repo_root, &selection.repos, env)?;
    let wanted = profile::resolve(
        &reg.profiles,
        &selection.profiles,
        &selection.items,
        &reg.items,
    )?;
    for (root, vendor) in &reg.repos {
        let cache = root.join(".task/wska-cache/external");
        for (name, ext) in &vendor.external {
            // stderr: stdout is the JSON a caller parses.
            if wanted.contains(name) && crate::sync::fetch_external(name, ext, &cache, false)? {
                eprintln!("fetch  {name}: {}", ext.upstream);
            }
        }
    }
    let path_var = env("PATH").unwrap_or_default();
    let has = |tool: &str| crate::doctor::resolves_in(&path_var, tool);
    let mut out = Vec::with_capacity(wanted.len());
    for name in &wanted {
        let Some(it) = reg.items.get(name) else {
            continue;
        };
        let (kind, path, description) = match it {
            // A vendored plugin is installed by a command, but its tree is
            // here: a caller can read the skills it ships.
            item::Item::Installer { root, .. } => {
                let dir = root.join("plugins").join(name);
                if dir.is_dir() {
                    let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
                    ("plugin", Some(dir), None)
                } else {
                    ("installer", None, None)
                }
            }
            item::Item::Linked { kind, path, .. } => {
                let path = std::fs::canonicalize(path).unwrap_or_else(|_| path.clone());
                let description = match kind {
                    item::Kind::Skill => crate::catalog::description(&path.join("SKILL.md")),
                    item::Kind::Agent | item::Kind::Mcp => None,
                };
                let kind = match kind {
                    item::Kind::Skill => "skill",
                    item::Kind::Agent => "agent",
                    item::Kind::Mcp => "mcp",
                };
                (kind, Some(path), description)
            }
        };
        out.push(Resolved {
            name: name.clone(),
            kind,
            path,
            description,
            missing: crate::doctor::unsatisfied(
                reg.requires.get(name).map(Vec::as_slice).unwrap_or(&[]),
                &has,
            ),
        });
    }
    Ok(out)
}

fn names_or_dash(names: impl IntoIterator<Item = impl AsRef<str>>) -> String {
    let joined = names
        .into_iter()
        .map(|n| n.as_ref().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    if joined.is_empty() {
        "-".into()
    } else {
        joined
    }
}

/// Every item with its kind, whether it is installed in the `scope` target,
/// and the profiles that list it directly; or every profile with what it
/// includes and lists.
pub fn list(
    repo_root: &Path,
    profiles: bool,
    scope: Scope,
    agent: Agent,
    cwd: &Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<Table, AppError> {
    let target_dir = target::resolve(scope, agent, cwd, env)?;
    let reg = registry(repo_root, &recorded_repos(&target_dir)?, env)?;
    let cfg = &reg.profiles;
    let items = &reg.items;
    if profiles {
        let rows = cfg
            .profiles
            .iter()
            .map(|(name, p)| {
                vec![
                    name.clone(),
                    names_or_dash(&p.include),
                    names_or_dash(&p.items),
                ]
            })
            .collect();
        return Ok(Table {
            headers: vec!["PROFILE", "INCLUDES", "ITEMS"],
            rows,
        });
    }
    let states = crate::status::collect(items, &target_dir, &reg.owned)?;
    // wska cannot see what an installer wrote; the recorded selection is the
    // honest stand-in for "asked to be installed here".
    let recorded = match Selection::load(&target_dir)? {
        Some(s) => profile::resolve(cfg, &s.profiles, &s.items, items)?,
        None => Default::default(),
    };
    let rows = items
        .values()
        .zip(&states)
        .map(|(it, row)| {
            let kind = match it {
                item::Item::Linked { kind, .. } => match kind {
                    item::Kind::Skill => "skill",
                    item::Kind::Agent => "agent",
                    item::Kind::Mcp => "mcp",
                },
                item::Item::Installer { .. } => "installer",
            };
            use crate::status::State;
            let installed = match &row.state {
                State::Linked => "yes",
                State::MissingFromTarget => "-",
                State::InstallerUnmanaged if recorded.contains(it.name()) => "recorded",
                State::InstallerUnmanaged => "-",
                State::WrongTarget { .. } => "wrong-target",
                State::Dangling { .. } => "dangling",
                State::Foreign { .. } => "foreign",
                State::RealPath => "real-path",
            };
            let in_profiles = cfg
                .profiles
                .iter()
                .filter(|(_, p)| p.items.iter().any(|i| i == it.name()))
                .map(|(name, _)| name);
            vec![
                it.name().to_string(),
                kind.to_string(),
                installed.to_string(),
                names_or_dash(in_profiles),
            ]
        })
        .collect();
    Ok(Table {
        headers: vec!["ITEM", "KIND", "INSTALLED", "PROFILES"],
        rows,
    })
}

/// The target's recorded selection, each profile expanded to the items it
/// brings (includes followed).
pub fn list_recorded(
    repo_root: &Path,
    scope: Scope,
    agent: Agent,
    cwd: &Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<Table, AppError> {
    let target_dir = target::resolve(scope, agent, cwd, env)?;
    let path = target_dir.join(crate::selection::FILE);
    let recorded = Selection::load(&target_dir)?
        .ok_or_else(|| AppError::Refused(format!("no selection recorded in {}", path.display())))?;
    let reg = registry(repo_root, &recorded.repos, env)?;
    let mut rows = Vec::new();
    for url in &recorded.repos {
        rows.push(vec![url.clone(), "repo".into(), "-".into()]);
    }
    for name in &recorded.profiles {
        let brings = profile::resolve(&reg.profiles, std::slice::from_ref(name), &[], &reg.items)?;
        rows.push(vec![name.clone(), "profile".into(), names_or_dash(&brings)]);
    }
    for name in &recorded.items {
        rows.push(vec![name.clone(), "item".into(), name.clone()]);
    }
    Ok(Table {
        headers: vec!["NAME", "RECORDED AS", "ITEMS"],
        rows,
    })
}

pub fn sync(
    repo_root: &Path,
    sources: &[String],
    check: bool,
) -> Result<Vec<crate::sync::Outcome>, AppError> {
    let vendor = config::load_vendor(&repo_root.join("vendor.toml"))?;
    // A name that matches nothing would otherwise sync nothing and report
    // Clean, so a typo reads as "everything is up to date".
    for name in sources {
        if !vendor.sources.contains_key(name) && !vendor.external.contains_key(name) {
            return Err(crate::sync::SyncError::UnknownSource(name.clone()).into());
        }
    }
    let cache = repo_root.join(".task/wska-cache");
    let mut out = Vec::new();
    for (name, source) in &vendor.sources {
        if !sources.is_empty() && !sources.contains(name) {
            continue;
        }
        out.extend(crate::sync::sync_source(
            name, source, repo_root, &cache, check,
        )?);
    }
    // Externals carry no hashes, so --check has nothing to compare and only
    // the licence is reported; a real sync re-clones them.
    for (name, ext) in &vendor.external {
        if !sources.is_empty() && !sources.contains(name) {
            continue;
        }
        if ext.licence.is_none() {
            out.push(crate::sync::Outcome::MissingLicence {
                source: name.clone(),
            });
        }
        if !check {
            crate::sync::fetch_external(name, ext, &cache.join("external"), true)?;
            out.push(crate::sync::Outcome::Fetched {
                skill: name.clone(),
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::Table;

    #[test]
    fn a_short_row_prints_blank_cells_instead_of_panicking() {
        let table = Table {
            headers: vec!["NAME", "KIND", "PROFILES"],
            rows: vec![vec!["wska".into()]],
        };
        assert_eq!(table.to_string(), "NAME  KIND  PROFILES\nwska        \n");
    }
}
