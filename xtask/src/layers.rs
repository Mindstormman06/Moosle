use std::process::Command;

use serde_json::Value;

// The allowed dependency edges between workspace crates, from the foundation up.
// A new crate gets a row here in the same commit that adds it to the workspace.
const LAYERS: &[(&str, &[&str])] = &[
    ("moosle-core", &[]),
    ("moosle-cache", &["moosle-core"]),
    ("moosle-moodle", &["moosle-core"]),
    ("moosle-office", &["moosle-core"]),
    ("moosle-storage", &["moosle-core"]),
    ("moosle-service", &["moosle-core"]),
    (
        "moosle-app",
        &[
            "moosle-core",
            "moosle-cache",
            "moosle-moodle",
            "moosle-office",
            "moosle-storage",
            "moosle-service",
        ],
    ),
    ("xtask", &[]),
];

// External crates that only the named crate may use, because they are the
// integration that crate exists to wrap.
const OWNED: &[(&str, &str)] = &[
    ("tauri", "moosle-app"),
    ("reqwest", "moosle-moodle"),
    ("keyring", "moosle-storage"),
    ("rusqlite", "moosle-cache"),
];

// Crates the domain model may not depend on, because they do I/O.
const CORE_FORBIDDEN: &[&str] = &["tokio", "async-std", "futures"];

/// A violation of the layer rules found in `cargo metadata`.
///
/// Holds the crate that broke the rule and a sentence saying which rule.
struct Violation {
    package: String,
    reason: String,
}

pub fn check() -> Result<(), String> {
    let packages = workspace_packages()?;
    let violations: Vec<Violation> = packages
        .iter()
        .flat_map(|(name, deps)| violations_for(name, deps))
        .collect();
    if violations.is_empty() {
        println!("crate layers ok ({} crates)", packages.len());
        return Ok(());
    }
    for v in &violations {
        eprintln!("  {}: {}", v.package, v.reason);
    }
    Err(format!("{} layer violation(s)", violations.len()))
}

fn violations_for(name: &str, deps: &[String]) -> Vec<Violation> {
    let fail = |reason: String| Violation {
        package: name.to_string(),
        reason,
    };
    let Some((_, allowed)) = LAYERS.iter().find(|(crate_name, _)| *crate_name == name) else {
        return vec![fail(
            "is not in the layer table in xtask/src/layers.rs".into(),
        )];
    };
    let mut found = Vec::new();
    for dep in deps {
        let is_workspace = LAYERS.iter().any(|(crate_name, _)| crate_name == dep);
        if is_workspace && !allowed.contains(&dep.as_str()) {
            found.push(fail(format!("may not depend on {dep}")));
        }
        for (prefix, owner) in OWNED {
            if dep.starts_with(prefix) && name != *owner {
                found.push(fail(format!(
                    "depends on {dep}, which only {owner} may use"
                )));
            }
        }
        if name == "moosle-core" && CORE_FORBIDDEN.contains(&dep.as_str()) {
            found.push(fail(format!(
                "is the domain model and may not depend on {dep}"
            )));
        }
    }
    found
}

fn workspace_packages() -> Result<Vec<(String, Vec<String>)>, String> {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .output()
        .map_err(|e| format!("could not run cargo metadata: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let metadata: Value =
        serde_json::from_slice(&output.stdout).map_err(|e| format!("bad cargo metadata: {e}"))?;
    let packages = metadata["packages"]
        .as_array()
        .ok_or("cargo metadata has no packages")?;
    Ok(packages
        .iter()
        .map(|p| {
            let name = p["name"].as_str().unwrap_or_default().to_string();
            let deps = p["dependencies"]
                .as_array()
                .map(|deps| {
                    deps.iter()
                        .filter_map(|d| d["name"].as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            (name, deps)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catches_upward_and_owned_dependencies() {
        let deps = vec!["moosle-service".to_string(), "tauri".to_string()];
        let found = violations_for("moosle-moodle", &deps);
        assert_eq!(found.len(), 2);
        assert!(violations_for("moosle-app", &["tauri".into(), "moosle-core".into()]).is_empty());
        assert_eq!(violations_for("moosle-new", &[]).len(), 1);
        assert_eq!(violations_for("moosle-core", &["futures".into()]).len(), 1);
    }
}
