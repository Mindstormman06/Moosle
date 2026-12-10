use std::process::Command;

use crate::layers;

#[cfg(target_os = "windows")]
const NPM: &str = "npm.cmd";
#[cfg(not(target_os = "windows"))]
const NPM: &str = "npm";

/// One step of a check run: a command line, or the in-process layer check.
///
/// Steps run in order and stop at the first failure, so the error names the
/// check that broke.
enum Step {
    Run {
        label: &'static str,
        program: &'static str,
        args: &'static [&'static str],
        env: &'static [(&'static str, &'static str)],
    },
    Layers,
}

/// An ordered list of steps that `cargo xtask` runs.
///
/// `ci` holds every check a branch must pass before it is merged; the other
/// constructors hold single maintenance jobs.
pub struct Task {
    steps: Vec<Step>,
}

impl Task {
    pub fn ci() -> Self {
        Self {
            steps: vec![
                cargo("format", &["fmt", "--all", "--check"]),
                cargo(
                    "build",
                    &[
                        "build",
                        "--workspace",
                        "--all-targets",
                        "--exclude",
                        "xtask",
                    ],
                ),
                cargo(
                    "clippy",
                    &[
                        "clippy",
                        "--workspace",
                        "--all-targets",
                        "--all-features",
                        "--",
                        "-D",
                        "warnings",
                    ],
                ),
                cargo("test", &["test", "--workspace"]),
                Step::Layers,
                npm("frontend lint", &["run", "lint"]),
                npm("frontend typecheck", &["run", "typecheck"]),
                npm("frontend build", &["run", "build"]),
            ],
        }
    }

    pub fn write_bindings() -> Self {
        Self {
            steps: vec![Step::Run {
                label: "bindings",
                program: "cargo",
                args: &["test", "--package", "moosle-app", "--lib", "bindings"],
                env: &[("MOOSLE_WRITE_BINDINGS", "1")],
            }],
        }
    }

    pub fn run(&self) -> Result<(), String> {
        for step in &self.steps {
            match step {
                Step::Layers => {
                    println!("==> layers");
                    layers::check()?;
                }
                Step::Run {
                    label,
                    program,
                    args,
                    env,
                } => {
                    println!("==> {label}");
                    let status = Command::new(program)
                        .args(*args)
                        .envs(env.iter().copied())
                        .status()
                        .map_err(|e| format!("could not start {program}: {e}"))?;
                    if !status.success() {
                        return Err(format!("{label} failed ({status})"));
                    }
                }
            }
        }
        println!("\nall checks passed");
        Ok(())
    }
}

fn cargo(label: &'static str, args: &'static [&'static str]) -> Step {
    Step::Run {
        label,
        program: "cargo",
        args,
        env: &[],
    }
}

fn npm(label: &'static str, args: &'static [&'static str]) -> Step {
    Step::Run {
        label,
        program: NPM,
        args,
        env: &[],
    }
}
