# Guidelines (Rust + Tauri 2)

## Size

- A type (struct, enum or trait), counting all its `impl` blocks, is about 256 lines at most.
- Functions and methods are about 64 lines at most.
- A module longer than that is split into submodules by what its parts are, not by where the line fell: each part is a type or module that can be named.

## Comments

- Every struct, enum and trait has a `///` doc comment, and nothing else does: no doc comments on functions, methods, fields, variants, constants or modules (`//!`).
- The doc comment's first line is 1-2 sentences that say what the type is.
- The doc comment's body says in more detail what the type does: what it holds, what invariants it guarantees, what a reader needs to know before using it.
- Doc comments describe the type as it is. They never refer to how it used to work, what it replaced, or what is planned.
- Every other comment is a regular `//` comment of 1-2 sentences, and only where the code cannot say it.
- Every `unsafe` block has a `// SAFETY:` comment saying why the block is sound.
- No giant comments, no comments on every member, no history.
- The `missing_docs` lint stays off, because it would require doc comments that this section forbids.
- The frontend follows the same rules: one `/** */` block on each exported component or class, and `//` comments everywhere else.

## Code

- No re-defining shared code. Behavior that more than one type needs (loading a resource, reading a table, formatting a value) lives in one type, trait or function that the others call.
- No ad-hoc copies. A second definition that works slightly differently "for convenience" is a design bug. Extend the shared code instead, with a parameter, a trait method or a generic.
- Always abstract the shared part.
- Types that cross the IPC boundary are defined once in Rust, and the TypeScript bindings are generated from them (with `tauri-specta` or `ts-rs`). They are never written by hand a second time in the frontend. A check fails the build when the generated bindings are out of date.
- Nothing is temporary: no stopgaps, no "for now". `todo!()`, `unimplemented!()` and `dbg!()` never reach a merged branch.
- `// TODO:` is for work that genuinely has to wait. It says what the code does today and what would remove the limitation. Keep them sparse.
- A stopgap that prevents a partial implementation is the one allowed workaround. It is marked `// TODO:` and says it exists to prevent a partial implementation.
- The Rust code compiles with no warnings and passes `cargo clippy --all-targets --all-features -- -D warnings`. The frontend is TypeScript in `strict` mode and passes `tsc --noEmit`.

## Crates

- The project is a Cargo workspace, and its crates are the layers. Dependencies point down, from the foundation (core utilities, the domain model) up to the Tauri application crate. A crate never depends on a crate above it.
- Cargo already forbids cycles. The allowed edges are kept in one table, either `cargo-deny`'s `[bans]` with `wrappers` or an `xtask` check over `cargo metadata`, and that table fails the build's checks when a crate reaches further than it allows.
- Tools cannot enforce layers inside a crate, so any boundary that has to hold is a crate boundary.
- Code that knows about a specific external format, data source or integration lives only in that integration's own crate. Everything else works on the domain model's types, and asks a shared trait defined in the core for what an integration provides.
- Only the adapter crate talks to an external system (a database, a graphics API such as `wgpu`, a network service). Everything else asks that layer for what it needs, through a trait.
- The domain model crate holds data and traits only: no I/O, no UI, no external calls. Its `Cargo.toml` has no `tauri`, no I/O runtime and no adapter crate.
- Only the application crate depends on `tauri`. No Tauri type (`AppHandle`, `State`, `Window`) appears in a crate below it.
- Crates are named under the project (`app-editor`, `app-integration-foo`), and so are their modules (`app_editor::state`). `use` paths are absolute, starting from `crate::` or a crate name, never `super::`. The one exception is `use super::*;` in a `#[cfg(test)]` module.
- A new crate is added to the workspace `members` and to the dependency table in the same commit. An empty crate is not created: a crate appears when the first thing that belongs in it does.

## Layers

- Frontend components read state through a context or store, and ask for work through one actions module that wraps the generated command bindings. They never call `invoke` directly, and they hold no reference to Tauri's app or window handles.
- `#[tauri::command]` functions are thin. They take `State<'_, T>` and their arguments, call into the application layer, and map the result. They contain no logic of their own.
- Code below the application crate receives what it needs (a state handle, a trait object for an adapter) as parameters. When that code has to emit events, it calls a trait that the application crate implements with `AppHandle`.
- State lives in the state layer. In Rust it is Tauri managed state (`app.manage`), owned by the application crate. In the frontend it is the store. Mutable state never goes in `static`, `static mut`, `OnceLock`, `LazyLock` or `lazy_static` globals, or in module-level variables of a component.
- Each window has a capability file in `src-tauri/capabilities/` that lists only the commands and plugin permissions that window uses. No permission is wider than that, and no remote URL is granted IPC access.
- Test, self-check and debugging code does not ship. Tests live in `#[cfg(test)]` modules or `tests/`. Debug-only commands and devtools sit behind `#[cfg(debug_assertions)]` or a non-default feature, so the release bundle does not include them.

## Errors

- An error is either handled (the user is told, and the cause is logged through `log`) or propagated with `?`.
- Library crates define their error types with `thiserror`. Commands return `Result<T, E>`, where `E` is a serializable error that the frontend can show.
- `unwrap()` is not used outside tests. `expect()` is allowed only for an invariant that cannot fail, and its message states that invariant.
- No catch-alls: no `Err(_) =>`, `.ok()`, `let _ =` or `unwrap_or_default()` that discards an error. Discarding an error is allowed only for a best-effort operation, and it matches the error variants it expects, with a comment that says what is lost.
- Output goes through the `log` facade (wired to `tauri-plugin-log`), not `println!`, `eprintln!` or `dbg!`, outside of command-line tools. The frontend logs through the plugin's JS API, not `console.log`.

## Platforms

- The supported platforms are listed in the project (desktop, and iOS or Android if targeted), and they match the bundle targets in `tauri.conf.json`.
- A call into the operating system is guarded by `#[cfg(target_os = "…")]`. It has an answer for every other supported platform, even if the answer is "not available", with a final `#[cfg(not(any(…)))]` arm.
- Paths are `Path` and `PathBuf` built with `join`, never with `format!` or string concatenation. They are compared through one shared helper, never a hard-coded case rule. A path inside a data format or archive uses `/`. The frontend builds paths with `@tauri-apps/api/path`.
- Anything a Tauri plugin or `app.path()` already does for every platform goes through it, not through a native call or a platform crate. That covers the clipboard (`tauri-plugin-clipboard-manager`), dialogs (`tauri-plugin-dialog`), file locations (`app.path()`), opening URLs and files (`tauri-plugin-opener`) and notifications (`tauri-plugin-notification`).

## Process

- One system per branch, and one commit per type or per concern.
- A refactor changes no behavior. If behavior has to change, it is its own commit and says so.
- Before a branch is merged, all of these pass: `cargo build`, `cargo test`, `cargo fmt --check`, `cargo clippy` (as above), the crate dependency check, the bindings check, and the frontend build, linter and `tsc`.
- Commits are authored by the person doing the work, with no co-author trailers.

## Enforcement

The lints that back these rules are set once for the whole workspace. Each crate opts in with `[lints] workspace = true`.

```toml
# Cargo.toml
[workspace.lints.rust]
unsafe_op_in_unsafe_fn = "deny"

[workspace.lints.clippy]
too_many_lines = "deny"
todo = "deny"
unimplemented = "deny"
dbg_macro = "deny"
unwrap_used = "deny"
print_stdout = "deny"
print_stderr = "deny"
undocumented_unsafe_blocks = "deny"
```

```toml
# clippy.toml
too-many-lines-threshold = 64
allow-unwrap-in-tests = true
allow-dbg-in-tests = true
allow-print-in-tests = true
```

Command-line tools in the workspace set `print_stdout` and `print_stderr` back to `allow` in their own crate.
