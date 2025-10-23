#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::process;

use calm_io::stdout as println;
use camino::Utf8Path;
use camino::Utf8PathBuf;
use clap::Parser;
use miette::miette;
use miette::Context;
use miette::IntoDiagnostic;

mod shell;
use shell::Shell;
use shell::ShellKind;

mod nix;

/// Environment variable that indicates that the Nix profile has already been sourced.
///
/// This is set when a Nix profile script is sourced:
/// - `$HOME/.nix-profile/etc/profile.d/nix.sh`
/// - `/nix/var/nix/profiles/default/etc/profile.d/nix-daemon.sh`
///
/// We export this variable to prevent the profile script from being sourced twice, clobbering the
/// `$PATH`.
///
/// See: <https://github.com/MercuryTechnologies/nix-your-shell/issues/25>
const NIX_SOURCED_VAR: &str = "__ETC_PROFILE_NIX_SOURCED";

/// A `nix` and `nix-shell` wrapper for shells other than `bash`.
///
/// Use by adding `nix-your-shell | source` to your shell configuration.
#[derive(Debug, Clone, Parser)]
#[command(version, author, about)]
#[command(max_term_width = 100, disable_help_subcommand = true)]
pub struct Opts {
    /// Log filter directives, of the form `target[span{field=value}]=level`, where all components
    /// except the level are optional.
    ///
    /// Try `debug` or `trace`.
    #[arg(long, default_value = "info", env = "NIX_YOUR_SHELL_LOG")]
    log: String,

    /// Print absolute paths to `nix-your-shell` in shell environment code.
    ///
    /// Note that this will not transform the shell argument to an absolute path.
    ///
    /// Absolute paths are automatically printed if `nix-your-shell` isn't on the `$PATH`.
    #[arg(long)]
    absolute: bool,

    /// Use `nom` (`nix-output-monitor`) instead of `nix` for running commands.
    #[arg(long)]
    nom: bool,

    /// Fix bash by prepending bashInteractive to PATH in nix shells.
    ///
    /// This ensures that running `bash` in a nix develop environment uses interactive bash
    /// with readline support, rather than the minimal bash from stdenv.
    #[arg(long)]
    fix_bash: bool,

    /// Persist the shell by setting $SHELL to the user's actual shell in nix shells.
    ///
    /// This ensures that $SHELL points to the configured shell (e.g., zsh) rather than
    /// the default bash from stdenv.
    #[arg(long)]
    persist_shell: bool,

    /// The shell to use for wrapped commands and the shell environment.
    /// This can be an executable name like `fish` or the path to an executable like
    /// `/opt/homebrew/bin/fish`.
    shell: String,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Clone, clap::Subcommand)]
pub enum Command {
    /// Print the shell environment code to use `nix-your-shell`.
    ///
    /// This generally prints functions for `nix` and `nix-shell` which will instead call
    /// `nix-your-shell nix ...` and `nix-your-shell nix-shell ...`.
    Env,
    /// Execute a `nix-shell` command, running the shell if no command is explicitly given.
    NixShell { args: Vec<String> },
    /// Execute a `nix` command, running the shell if no command is explicitly given.
    Nix { args: Vec<String> },
}

impl Default for Command {
    fn default() -> Self {
        Self::Env
    }
}

fn main() -> miette::Result<()> {
    let opts = Opts::parse();
    install_tracing(&opts.log)?;

    let shell = Shell::from_path(&opts.shell)?;
    tracing::debug!(%shell, input=opts.shell, "Detected shell");

    match opts.command.unwrap_or_default() {
        Command::Env => {
            let template = match shell.kind {
                ShellKind::Zsh | ShellKind::Bash => {
                    include_str!("../data/env.sh.j2")
                }

                ShellKind::Fish => {
                    include_str!("../data/env.fish.j2")
                }

                ShellKind::Nushell => {
                    include_str!("../data/env.nu.j2")
                }

                ShellKind::Xonsh => {
                    include_str!("../data/env.xsh.j2")
                }

                ShellKind::Other(shell) => {
                    return Err(miette!(
                        "I don't know how to generate a shell environment for `{shell}`\n\
                        Note: Supported shells are: `zsh`, `fish`, `nushell`, `xonsh`, and `bash`"
                    ))
                }
            };

            let current_exe =
                current_exe().wrap_err("Unable to determine absolute path of `nix-your-shell`")?;

            let formatted = minijinja::render!(
                template,
                executable => if opts.absolute || !executable_is_on_path(&current_exe)? {
                    current_exe.as_str()
                } else {
                    "nix-your-shell"
                },
                extra_args => {
                    let mut args = vec![];
                    if opts.nom {
                        args.push("--nom");
                    }
                    if opts.fix_bash {
                        args.push("--fix-bash");
                    }
                    if opts.persist_shell {
                        args.push("--persist-shell");
                    }
                    args
                },
                shell => shell.path.as_str(),
            );

            let _ = println!("{formatted}");
            Ok(())
        }

        Command::NixShell { args } => {
            // Check env var first (allows override), then fall back to flag
            let should_fix_bash = std::env::var("NIX_YOUR_SHELL_FIX_BASH")
                .map(|v| v != "0" && !v.is_empty())
                .unwrap_or(opts.fix_bash);

            let bash_interactive_path = if should_fix_bash {
                tracing::debug!("Getting bashInteractive path");
                match get_bash_interactive_path() {
                    Ok(path) => Some(path),
                    Err(e) => {
                        tracing::warn!("Failed to get bashInteractive path: {}", e);
                        None
                    }
                }
            } else {
                None
            };

            // Check env var first (allows override), then fall back to flag
            let should_persist_shell = std::env::var("NIX_YOUR_SHELL_PERSIST_SHELL")
                .map(|v| v != "0" && !v.is_empty())
                .unwrap_or(opts.persist_shell);

            let persist_shell_path = if should_persist_shell {
                // Use the current $SHELL if available, otherwise fall back to shell.path
                std::env::var("SHELL").ok().or_else(|| Some(shell.path.as_str().to_string()))
            } else {
                None
            };

            let new_args = nix::transform_nix_shell(args, shell.path.as_str(), bash_interactive_path.as_deref(), persist_shell_path.as_deref());
            let prog = if opts.nom { "nom-shell" } else { "nix-shell" };
            let command =
                shell_words::join(std::iter::once(prog).chain(new_args.iter().map(|s| s.as_str())));
            tracing::debug!(
                %command,
                "Launching nix-shell"
            );

            Err(process::Command::new(prog)
                .args(new_args)
                .env(NIX_SOURCED_VAR, "1")
                .exec())
            .into_diagnostic()
            .wrap_err_with(|| format!("Unable to launch {command}"))
        }

        Command::Nix { args } => {
            // Check env var first (allows override), then fall back to flag
            let should_fix_bash = std::env::var("NIX_YOUR_SHELL_FIX_BASH")
                .map(|v| v != "0" && !v.is_empty())
                .unwrap_or(opts.fix_bash);

            let bash_interactive_path = if should_fix_bash {
                tracing::debug!("Getting bashInteractive path");
                match get_bash_interactive_path() {
                    Ok(path) => Some(path),
                    Err(e) => {
                        tracing::warn!("Failed to get bashInteractive path: {}", e);
                        None
                    }
                }
            } else {
                None
            };

            // Check env var first (allows override), then fall back to flag
            let should_persist_shell = std::env::var("NIX_YOUR_SHELL_PERSIST_SHELL")
                .map(|v| v != "0" && !v.is_empty())
                .unwrap_or(opts.persist_shell);

            let persist_shell_path = if should_persist_shell {
                // Use the current $SHELL if available, otherwise fall back to shell.path
                std::env::var("SHELL").ok().or_else(|| Some(shell.path.as_str().to_string()))
            } else {
                None
            };

            let new_args = nix::transform_nix(args, shell.path.as_str(), bash_interactive_path.as_deref(), persist_shell_path.as_deref());
            let prog = if opts.nom
                && new_args
                    .subcommand
                    .map(|subcommand| ["shell", "build", "develop"].contains(&subcommand.as_str()))
                    .unwrap_or(false)
            {
                "nom"
            } else {
                "nix"
            };
            let command = shell_words::join(
                std::iter::once(prog).chain(new_args.args.iter().map(|s| s.as_str())),
            );
            tracing::debug!(%command, "Launching nix");

            Err(process::Command::new(prog)
                .args(new_args.args)
                .env(NIX_SOURCED_VAR, "1")
                .exec())
            .into_diagnostic()
            .wrap_err_with(|| format!("Unable to launch {command}"))
        }
    }
}

fn install_tracing(filter_directives: &str) -> miette::Result<()> {
    use tracing_subscriber::layer::SubscriberExt;
    use tracing_subscriber::util::SubscriberInitExt;
    use tracing_subscriber::Layer;

    let env_filter = tracing_subscriber::EnvFilter::try_new(filter_directives).into_diagnostic()?;

    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_writer(std::io::stderr)
        .without_time()
        .with_filter(env_filter);

    let registry = tracing_subscriber::registry();

    registry.with(fmt_layer).init();

    Ok(())
}

/// Get the path to the current executable.
fn current_exe() -> miette::Result<Utf8PathBuf> {
    Utf8PathBuf::from_path_buf(
        std::env::current_exe()
            .into_diagnostic()
            .wrap_err("Unable to determine current executable")?,
    )
    .map_err(|path_buf| miette!("Path is not UTF-8: {path_buf:?}"))
}

fn executable_is_on_path(executable: &Utf8Path) -> miette::Result<bool> {
    let directory = executable
        .parent()
        .ok_or_else(|| miette!("Executable has no parent directory: {executable:?}"))?;
    let path = std::env::var("PATH")
        .into_diagnostic()
        .wrap_err("Failed to get $PATH environment variable")?;
    Ok(path
        .split(':')
        .map(Utf8Path::new)
        .any(|component| component == directory))
}

/// Get the path to bashInteractive's bin directory.
///
/// This evaluates `nixpkgs#bashInteractive.outPath` and appends `/bin`.
fn get_bash_interactive_path() -> miette::Result<Utf8PathBuf> {
    let output = std::process::Command::new("nix")
        .args(["eval", "--raw", "nixpkgs#bashInteractive.outPath"])
        .output()
        .into_diagnostic()
        .wrap_err("Failed to run `nix eval nixpkgs#bashInteractive.outPath`")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(miette!(
            "nix eval failed with status {}: {}",
            output.status,
            stderr
        ));
    }

    let out_path = String::from_utf8(output.stdout)
        .into_diagnostic()
        .wrap_err("nix eval output is not valid UTF-8")?;

    let mut bin_path = Utf8PathBuf::from(out_path.trim());
    bin_path.push("bin");

    Ok(bin_path)
}
