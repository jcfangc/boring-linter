use std::ffi::OsStr;
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{fs, io};

use boring_linter::rust::{check_sqlx_metadata, sqlx_workspace_root};
use boring_linter::{Diagnostic, Severity};
use clap::Args;

use crate::{Format, render, validate_file};

#[derive(Args)]
pub(crate) struct SqlxMetadataArgs {
    #[arg(default_value = "Cargo.toml")]
    manifest: PathBuf,
    /// Run SQLx's native check against BORING_LINTER_SQLX_TEST_DATABASE_URL.
    #[arg(long, group = "native_check")]
    prepare_check: bool,
    /// Build a fresh SQLite database from these migrations, then run the native metadata check.
    #[arg(long, group = "native_check")]
    prepare_sqlite_from: Option<PathBuf>,
    /// Compile every Cargo target in SQLx offline mode using a fresh target directory.
    #[arg(long, group = "native_check")]
    offline_check: bool,
    /// Select Cargo features for the native check.
    #[arg(long, requires = "native_check", conflicts_with = "all_features")]
    features: Option<String>,
    #[arg(long, requires = "native_check")]
    all_features: bool,
    #[arg(long, requires = "native_check")]
    no_default_features: bool,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

pub(crate) fn run_sqlx_metadata(args: SqlxMetadataArgs) -> io::Result<bool> {
    validate_file(&args.manifest)?;
    let workspace = sqlx_workspace_root(&args.manifest)?;
    let findings = check_sqlx_metadata(&workspace)?;
    if findings.is_empty() {
        if args.prepare_check {
            const TEST_DATABASE: &str = "BORING_LINTER_SQLX_TEST_DATABASE_URL";
            let database = std::env::var_os(TEST_DATABASE)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| io::Error::other(format!("{TEST_DATABASE} must point to the temporary database created from the current migrations")))?;
            prepare_check(&workspace, &args, &database, None)?;
        }
        if let Some(source) = &args.prepare_sqlite_from {
            prepare_sqlite(&workspace, &args, source)?;
        }
        if args.offline_check {
            offline_check(&workspace, &args)?;
        }
    }
    let current = std::env::current_dir()?;
    let diagnostics: Vec<_> = findings.iter().map(|finding| Diagnostic {
        rule: "SQLX_OFFLINE_METADATA",
        path: finding.path.strip_prefix(&current).unwrap_or(&finding.path),
        line: 1,
        severity: Severity::Error,
        cause: finding.cause.into(),
        remedy: "Generate query metadata at the workspace root with cargo sqlx prepare --workspace -- --all-targets and add it to Git.",
        exemption_reason: None,
    }).collect();
    render(io::stdout().lock(), args.format, &diagnostics)?;
    Ok(!diagnostics.is_empty())
}

fn prepare_check(
    workspace: &Path,
    args: &SqlxMetadataArgs,
    database: &OsStr,
    isolation: Option<(&Path, &Path)>,
) -> io::Result<()> {
    let mut command = sqlx_command(workspace, database);
    command.args([
        "prepare",
        "--check",
        "--workspace",
        "--no-dotenv",
        "--",
        "--all-targets",
    ]);
    args.apply_features(&mut command);
    if let Some((config, target)) = isolation {
        command
            .env("CARGO_TARGET_DIR", target)
            .arg("--target-dir")
            .arg(target)
            .arg("--config")
            .arg(config);
    }
    let status = command.status()?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "cargo sqlx prepare --check failed ({status}). Run the native command in the temporary database environment for details."
        )));
    }
    Ok(())
}

fn sqlx_command(workspace: &Path, database: &OsStr) -> Command {
    let mut command = Command::new("cargo");
    command
        .current_dir(workspace)
        .arg("sqlx")
        .env("DATABASE_URL", database)
        .env("SQLX_OFFLINE", "false")
        // Preserve JSON stdout and keep native connection details out of diagnostics.
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}

fn prepare_sqlite(workspace: &Path, args: &SqlxMetadataArgs, source: &Path) -> io::Result<()> {
    let source = fs::canonicalize(source)?;
    if !source.is_dir() {
        return Err(io::Error::other("Expected a SQLite migration directory."));
    }
    let temporary = tempfile::Builder::new()
        .prefix("boring-sqlx-db-")
        .tempdir()?;
    let directory = temporary.path().canonicalize()?;
    let database = sqlite_file_url(&directory.join("test.db"))?;
    // rust-lld can treat percent signs in link input paths as substitutions.
    let alternate_target = if cfg!(unix) && directory.as_os_str().as_encoded_bytes().contains(&b'%')
    {
        Some(
            tempfile::Builder::new()
                .prefix("boring-sqlx-target-")
                .tempdir_in("/tmp")?,
        )
    } else {
        None
    };
    let target = alternate_target.as_ref().map_or_else(
        || directory.join("target"),
        |target| target.path().to_path_buf(),
    );
    let result = (|| {
        let config = directory.join("cargo-env.toml");
        let fallback = toml::Value::String(
            directory
                .to_str()
                .ok_or_else(|| io::Error::other("The temporary SQLite directory is not UTF-8."))?
                .into(),
        );
        // Cargo [env] can override subprocess variables when force is set.
        // Force the database and live checking; let SQLx set its own scratch paths.
        fs::write(
            &config,
            format!(
                "[env]\nDATABASE_URL = {{ value = {database:?}, force = true, relative = false }}\n\
                 SQLX_OFFLINE = {{ value = \"false\", force = true, relative = false }}\n\
                 SQLX_OFFLINE_DIR = {{ value = {fallback}, force = false, relative = false }}\n\
                 SQLX_TMP = {{ value = {fallback}, force = false, relative = false }}\n"
            ),
        )?;
        let status = sqlx_command(workspace, database.as_ref())
            .args(["database", "setup", "--no-dotenv", "--source"])
            .arg(&source)
            .status()?;
        if !status.success() {
            return Err(io::Error::other(format!(
                "cargo sqlx database setup failed ({status}) for the selected migrations."
            )));
        }
        prepare_check(workspace, args, database.as_ref(), Some((&config, &target)))
    })();
    // Keep the migration or prepare failure as the primary error.
    result
        .and(temporary.close())
        .and(alternate_target.map_or(Ok(()), tempfile::TempDir::close))
}

fn sqlite_file_url(path: &Path) -> io::Result<String> {
    let path = path
        .to_str()
        .ok_or_else(|| io::Error::other("The temporary SQLite filename is not UTF-8."))?;
    let mut url = String::from("sqlite://");
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"/:-._~".contains(&byte) {
            url.push(char::from(byte));
        } else {
            write!(url, "%{byte:02X}").expect("writing to a String cannot fail");
        }
    }
    Ok(url)
}

fn offline_check(workspace: &Path, args: &SqlxMetadataArgs) -> io::Result<()> {
    let target = tempfile::Builder::new().prefix("boring-sqlx-").tempdir()?;
    let mut command = Command::new("cargo");
    command
        .current_dir(workspace)
        .args([
            "check",
            "--locked",
            "--workspace",
            "--all-targets",
            "--target-dir",
        ])
        .arg(target.path())
        .env("SQLX_OFFLINE", "true")
        .env("SQLX_OFFLINE_DIR", workspace.join(".sqlx"))
        .env_remove("DATABASE_URL")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    args.apply_features(&mut command);
    let status = command.status()?;
    target.close()?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "Cargo check in SQLx offline mode failed ({status}). Run cargo check with SQLX_OFFLINE=true for details."
        )));
    }
    Ok(())
}

impl SqlxMetadataArgs {
    fn apply_features(&self, command: &mut Command) {
        if let Some(features) = &self.features {
            command.arg("--features").arg(features);
        }
        if self.all_features {
            command.arg("--all-features");
        }
        if self.no_default_features {
            command.arg("--no-default-features");
        }
    }
}
