use camino::Utf8Path;

/// Arguments to a `nix` invocation.
#[derive(Debug)]
pub struct NixArgs {
    /// Arguments to the `nix` invocation, including the subcommand.
    pub args: Vec<String>,
    /// Subcommand to run, like `build` or `shell`.
    pub subcommand: Option<String>,
}

/// Transform arguments to a `nix` invocation to run the specified `command`.
///
/// Only modifies `nix develop` and `nix shell` commands.
/// If `bash_interactive_path` is provided, the command will be wrapped to prepend that path to $PATH.
/// If `persist_shell_path` is provided, the command will be wrapped to set $SHELL to that path.
pub fn transform_nix(args: Vec<String>, command: &str, bash_interactive_path: Option<&Utf8Path>, persist_shell_path: Option<&str>) -> NixArgs {
    let mut ret = Vec::with_capacity(args.len() + 2);

    let mut subcommand = None;

    let mut i = 0;
    while i < args.len() {
        ret.push(args[i].clone());

        match args[i].as_str() {
            "--help" | "--version"
                | "-c" | "--command"
                => {
                // We already have a command to run.
                return NixArgs {
                        args,
                        subcommand
                    };
            }

            // Two arguments
            "--option"
                | "--redirect"
                | "--override-flake"
                | "--arg"
                | "--argstr"
                | "--override-input"
                => {
                ret.push(args[i + 1].clone());
                ret.push(args[i + 2].clone());
                i += 2;
            }

            // One argument
            "--log-format"
            | "--access-tokens"
            | "--allowed-impure-host-deps"
            | "--allowed-uris"
            | "--allowed-users"
            | "--bash-prompt"
            | "--bash-prompt-prefix"
            | "--bash-prompt-suffix"
            | "--build-hook"
            | "--build-poll-interval"
            | "--build-users-group"
            | "--builders"
            | "--commit-lockfile-summary"
            | "--connect-timeout"
            | "--cores"
            | "--diff-hook"
            | "--download-attempts"
            | "--download-speed"
            | "--experimental-features"
            | "--extra-access-tokens"
            | "--extra-allowed-impure-host-deps"
            | "--extra-allowed-uris"
            | "--extra-allowed-users"
            | "--extra-experimental-features"
            | "--extra-extra-platforms"
            | "--extra-hashed-mirrors"
            | "--extra-nix-path"
            | "--extra-platforms"
            | "--extra-plugin-files"
            | "--extra-sandbox-paths"
            | "--extra-secret-key-files"
            | "--extra-substituters"
            | "--extra-system-features"
            | "--extra-trusted-public-keys"
            | "--extra-trusted-substituters"
            | "--extra-trusted-users"
            | "--flake-registry"
            | "--gc-reserved-space"
            | "--hashed-mirrors"
            | "--http-connections"
            | "--log-lines"
            | "--max-build-log-size"
            | "--max-free"
            | "--max-jobs"
            | "--max-silent-time"
            | "--min-free"
            | "--min-free-check-interval"
            | "--nar-buffer-size"
            | "--narinfo-cache-negative-ttl"
            | "--narinfo-cache-positive-ttl"
            | "--netrc-file"
            | "--nix-path"
            | "--plugin-files"
            | "--post-build-hook"
            | "--pre-build-hook"
            | "--repeat"
            | "--sandbox-paths"
            | "--secret-key-files"
            | "--stalled-download-timeout"
            | "--store"
            | "--substituters"
            | "--system"
            | "--system-features"
            | "--tarball-ttl"
            | "--timeout"
            | "--trusted-public-keys"
            | "--trusted-substituters"
            | "--trusted-users"
            | "--user-agent-suffix"
            // `nix develop` options
            | "-k" | "--keep"
            | "--phase"
            |"--profile"
            | "--unset"
            | "--eval-store"
            | "-I" | "--include"
            | "--inputs-from"
            | "--update-input"
            | "--expr"
            | "-f" | "--file"
            => {
                ret.push(args[i + 1].clone());
                i += 1;
            }

            // Zero arguments
            "--offline"
            | "--refresh"
            | "--debug"
            | "-L"
            | "--print-build-logs"
            | "--quiet"
            | "-v"
            | "--verbose"
            | "--accept-flake-config"
            | "--no-accept-flake-config"
            | "--allow-dirty"
            | "--no-allow-dirty"
            | "--allow-import-from-derivation"
            | "--no-allow-import-from-derivation"
            | "--allow-symlinked-store"
            | "--no-allow-symlinked-store"
            | "--allow-unsafe-native-code-during-evaluation"
            | "--no-allow-unsafe-native-code-during-evaluation"
            | "--auto-optimise-store"
            | "--no-auto-optimise-store"
            | "--builders-use-substitutes"
            | "--no-builders-use-substitutes"
            | "--compress-build-log"
            | "--no-compress-build-log"
            | "--darwin-log-sandbox-violations"
            | "--no-darwin-log-sandbox-violations"
            | "--enforce-determinism"
            | "--no-enforce-determinism"
            | "--eval-cache"
            | "--no-eval-cache"
            | "--fallback"
            | "--no-fallback"
            | "--fsync-metadata"
            | "--no-fsync-metadata"
            | "--http2"
            | "--no-http2"
            | "--ignore-try"
            | "--no-ignore-try"
            | "--impersonate-linux-26"
            | "--no-impersonate-linux-26"
            | "--keep-build-log"
            | "--no-keep-build-log"
            | "--keep-derivations"
            | "--no-keep-derivations"
            | "--keep-env-derivations"
            | "--no-keep-env-derivations"
            | "--keep-failed"
            | "--no-keep-failed"
            | "--keep-going"
            | "--no-keep-going"
            | "--keep-outputs"
            | "--no-keep-outputs"
            | "--preallocate-contents"
            | "--no-preallocate-contents"
            | "--print-missing"
            | "--no-print-missing"
            | "--pure-eval"
            | "--no-pure-eval"
            | "--require-sigs"
            | "--no-require-sigs"
            | "--restrict-eval"
            | "--no-restrict-eval"
            | "--run-diff-hook"
            | "--no-run-diff-hook"
            | "--sandbox"
            | "--no-sandbox"
            | "--sandbox-fallback"
            | "--no-sandbox-fallback"
            | "--show-trace"
            | "--no-show-trace"
            | "--substitute"
            | "--no-substitute"
            | "--sync-before-registering"
            | "--no-sync-before-registering"
            | "--trace-function-calls"
            | "--no-trace-function-calls"
            | "--trace-verbose"
            | "--no-trace-verbose"
            | "--use-case-hack"
            | "--no-use-case-hack"
            | "--use-registries"
            | "--no-use-registries"
            | "--use-sqlite-wal"
            | "--no-use-sqlite-wal"
            | "--warn-dirty"
            | "--no-warn-dirty"
            | "--relaxed-sandbox"
            // `nix develop` options
            | "--build"
            | "--check"
            | "--configure"
            | "--debugger"
            | "-i" | "--ignore-environment"
            | "--install"
            | "--installcheck"
            | "--unpack"
            | "--impure"
            | "--commit-lock-file"
            | "--no-registries"
            | "--no-update-lock-file"
            | "--no-write-lock-file"
            | "--recreate-lock-file"
            | "--derivation"
            => {}

            "build" | "develop" | "flake" | "help" | "profile" | "repl" | "run" | "search"
            | "shell" | "bundle" | "copy" | "edit" | "eval" | "fmt" | "log" | "path-info"
            | "registry" | "why-depends" | "daemon" | "describe-stores" | "hash" | "key"
            | "nar" | "print-dev-env" | "realisation" | "show-config" | "show-derivation"
            | "store" | "doctor" | "upgrade-nix" => {
                // Top-level subcommand.

                // Replace `subcommand` unless it already has a value.
                if subcommand.is_none() {
                    subcommand = Some(args[i].clone());
                }
            }

            _ => {
                // Unknown argument, ignore.
            }
        }

        i += 1;
    }

    // We want to add our `--command` flag right at the end, because `--command` makes *all the
    // rest of the positional arguments* get parsed as arguments to the command.
    //
    // Note that this behavior is unlike `nix-shell`, where the `--command` flag takes one argument
    // that may include spaces...
    match subcommand.as_deref() {
        Some("develop") | Some("shell") => {
            ret.push("--command".into());

            // If we need to wrap the command (for bash_interactive_path or persist_shell_path)
            if bash_interactive_path.is_some() || persist_shell_path.is_some() {
                // Use bashInteractive's bash if available, otherwise use the default bash
                let bash_bin = if let Some(bash_path) = bash_interactive_path {
                    format!("{}/bash", bash_path.as_str())
                } else {
                    "bash".into()
                };

                ret.push(bash_bin);
                ret.push("-c".into());

                // Build the wrapper command
                let mut wrapper_parts = Vec::new();

                if let Some(bash_path) = bash_interactive_path {
                    wrapper_parts.push(format!("export PATH={}:$PATH", bash_path.as_str()));
                }

                if let Some(shell_path) = persist_shell_path {
                    wrapper_parts.push(format!("export SHELL={}", shell_path));
                }

                wrapper_parts.push(format!("exec {}", command));

                ret.push(wrapper_parts.join(" && "));
            } else {
                ret.push(command.into());
            }
        }

        _ => {}
    }

    NixArgs {
        args: ret,
        subcommand,
    }
}

/// Transform arguments to a `nix-shell` invocation to run the specified `command`.
/// If `bash_interactive_path` is provided, the command will be wrapped to prepend that path to $PATH.
/// If `persist_shell_path` is provided, the command will be wrapped to set $SHELL to that path.
pub fn transform_nix_shell(args: Vec<String>, command: &str, bash_interactive_path: Option<&Utf8Path>, persist_shell_path: Option<&str>) -> Vec<String> {
    // Check if user already provided --command or --run
    for arg in &args {
        if arg == "--command" || arg == "--run" || arg == "--help" || arg == "--version" {
            return args;
        }
    }

    let mut ret = Vec::with_capacity(args.len() + 4);
    ret.push("--command".into());

    // If we need to wrap the command (for bash_interactive_path or persist_shell_path)
    // Note: nix-shell already executes --command using bashInteractive, so we don't need
    // to wrap it in "bash -c". We just need to export the variables and exec the command.
    if bash_interactive_path.is_some() || persist_shell_path.is_some() {
        let mut wrapper_parts = Vec::new();

        if let Some(bash_path) = bash_interactive_path {
            wrapper_parts.push(format!("export PATH={}:$PATH", bash_path.as_str()));
        }

        if let Some(shell_path) = persist_shell_path {
            wrapper_parts.push(format!("export SHELL={}", shell_path));
        }

        wrapper_parts.push(format!("exec {}", command));

        ret.push(wrapper_parts.join(" && "));
    } else {
        ret.push(command.into());
    }

    let mut i = 0;
    while i < args.len() {
        ret.push(args[i].clone());
        match args[i].as_str() {
            // Two arguments
            "--arg" | "--argstr"
                // `nix-store`
                | "--option"
                // From `nix-build` source...
                | "--override-flake"
                => {
                ret.push(args[i + 1].clone());
                ret.push(args[i + 2].clone());
                i += 2;
            }

            // One argument
            "--attr" | "-A" | "--exclude" | "--keep"
                | "-i" // Interpreter, shebang only
                // `nix-store`
                | "--add-root"
                // From `nix-build` source...
                | "--cores"
                | "--max-silent-time"
                | "--timeout"
                | "--store-uri"
                | "-I" | "--include"
                | "--eval-store"
                | "-o" | "--out-link"
                => {
                ret.push(args[i + 1].clone());
                i += 1;
            }

            // Zero arguments
            "--pure" | "--impure"
                // `--packages` changes the meaning of positional arguments, so we effectively
                // ignore it.
                | "-p" | "--packages"
                // Also changes meaning of positional arguments.
                | "-E" | "--expr"
                // `nix-store`
                | "--dry-run" | "--ignore-unknown" | "--check"
                // From `nix-build` source...
                | "-Q" | "--no-build-output"
                | "-K" | "--keep-failed"
                | "-k" | "--keep-going"
                | "--fallback"
                | "--readonly-mode"
                | "--no-gc-warning"
                | "--add-drv-link" | "--indirect"
                | "--no-out-link" | "--no-link"
                | "--drv-link"
                | "--repair"
                | "--run-env"
                => {
                // Nothing to skip.
            }

            _ => {
                // Unknown argument, ignore.
            }
        }

        i += 1;
    }

    ret
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transform_nix_develop_no_flags() {
        let args = vec!["develop".to_string()];
        let result = transform_nix(args, "zsh", None, None);

        assert_eq!(result.subcommand, Some("develop".to_string()));
        assert_eq!(result.args, vec!["develop", "--command", "zsh"]);
    }

    #[test]
    fn test_transform_nix_develop_with_fix_bash() {
        let args = vec!["develop".to_string()];
        let bash_path = Utf8Path::new("/nix/store/test-bash/bin");
        let result = transform_nix(args, "zsh", Some(bash_path), None);

        assert_eq!(result.subcommand, Some("develop".to_string()));
        assert_eq!(result.args.len(), 5);
        assert_eq!(result.args[0], "develop");
        assert_eq!(result.args[1], "--command");
        assert_eq!(result.args[2], "/nix/store/test-bash/bin/bash");
        assert_eq!(result.args[3], "-c");
        assert_eq!(
            result.args[4],
            "export PATH=/nix/store/test-bash/bin:$PATH && exec zsh"
        );
    }

    #[test]
    fn test_transform_nix_develop_with_persist_shell() {
        let args = vec!["develop".to_string()];
        let result = transform_nix(args, "zsh", None, Some("/usr/bin/zsh"));

        assert_eq!(result.subcommand, Some("develop".to_string()));
        assert_eq!(result.args.len(), 5);
        assert_eq!(result.args[0], "develop");
        assert_eq!(result.args[1], "--command");
        assert_eq!(result.args[2], "bash");
        assert_eq!(result.args[3], "-c");
        assert_eq!(
            result.args[4],
            "export SHELL=/usr/bin/zsh && exec zsh"
        );
    }

    #[test]
    fn test_transform_nix_develop_with_both_flags() {
        let args = vec!["develop".to_string()];
        let bash_path = Utf8Path::new("/nix/store/test-bash/bin");
        let result = transform_nix(args, "zsh", Some(bash_path), Some("/usr/bin/zsh"));

        assert_eq!(result.subcommand, Some("develop".to_string()));
        assert_eq!(result.args.len(), 5);
        assert_eq!(result.args[0], "develop");
        assert_eq!(result.args[1], "--command");
        assert_eq!(result.args[2], "/nix/store/test-bash/bin/bash");
        assert_eq!(result.args[3], "-c");
        assert_eq!(
            result.args[4],
            "export PATH=/nix/store/test-bash/bin:$PATH && export SHELL=/usr/bin/zsh && exec zsh"
        );
    }

    #[test]
    fn test_transform_nix_shell_no_flags() {
        let args = vec!["develop".to_string()];
        let result = transform_nix(args, "fish", None, None);

        assert_eq!(result.subcommand, Some("develop".to_string()));
        assert_eq!(result.args, vec!["develop", "--command", "fish"]);
    }

    #[test]
    fn test_transform_nix_preserves_args() {
        let args = vec![
            "develop".to_string(),
            "--impure".to_string(),
            ".#devShell".to_string(),
        ];
        let result = transform_nix(args, "zsh", None, None);

        assert_eq!(result.subcommand, Some("develop".to_string()));
        assert_eq!(
            result.args,
            vec!["develop", "--impure", ".#devShell", "--command", "zsh"]
        );
    }

    #[test]
    fn test_transform_nix_with_existing_command_returns_unchanged() {
        let args = vec![
            "develop".to_string(),
            "--command".to_string(),
            "bash".to_string(),
        ];
        let bash_path = Utf8Path::new("/nix/store/test-bash/bin");
        let result = transform_nix(args.clone(), "zsh", Some(bash_path), Some("/usr/bin/zsh"));

        // Should return original args unchanged when --command is already present
        assert_eq!(result.args, args);
    }

    #[test]
    fn test_transform_nix_build_unchanged() {
        let args = vec!["build".to_string(), ".#package".to_string()];
        let bash_path = Utf8Path::new("/nix/store/test-bash/bin");
        let result = transform_nix(args.clone(), "zsh", Some(bash_path), Some("/usr/bin/zsh"));

        // build command should not be transformed
        assert_eq!(result.args, args);
        assert_eq!(result.subcommand, Some("build".to_string()));
    }

    #[test]
    fn test_transform_nix_shell_command_no_flags() {
        let args = vec![];
        let result = transform_nix_shell(args, "zsh", None, None);

        assert_eq!(result, vec!["--command", "zsh"]);
    }

    #[test]
    fn test_transform_nix_shell_command_with_fix_bash() {
        let args = vec![];
        let bash_path = Utf8Path::new("/nix/store/test-bash/bin");
        let result = transform_nix_shell(args, "zsh", Some(bash_path), None);

        assert_eq!(result.len(), 2);
        assert_eq!(result[0], "--command");
        assert_eq!(result[1], "export PATH=/nix/store/test-bash/bin:$PATH && exec zsh");
    }

    #[test]
    fn test_transform_nix_shell_command_with_persist_shell() {
        let args = vec![];
        let result = transform_nix_shell(args, "zsh", None, Some("/usr/bin/zsh"));

        assert_eq!(result.len(), 2);
        assert_eq!(result[0], "--command");
        assert_eq!(result[1], "export SHELL=/usr/bin/zsh && exec zsh");
    }

    #[test]
    fn test_transform_nix_shell_command_with_both_flags() {
        let args = vec![];
        let bash_path = Utf8Path::new("/nix/store/test-bash/bin");
        let result = transform_nix_shell(args, "zsh", Some(bash_path), Some("/usr/bin/zsh"));

        assert_eq!(result.len(), 2);
        assert_eq!(result[0], "--command");
        assert_eq!(
            result[1],
            "export PATH=/nix/store/test-bash/bin:$PATH && export SHELL=/usr/bin/zsh && exec zsh"
        );
    }

    #[test]
    fn test_transform_nix_shell_command_preserves_args() {
        let args = vec![
            "--pure".to_string(),
            "-p".to_string(),
            "hello".to_string(),
        ];
        let result = transform_nix_shell(args, "fish", None, None);

        assert_eq!(
            result,
            vec!["--command", "fish", "--pure", "-p", "hello"]
        );
    }

    #[test]
    fn test_transform_nix_shell_command_with_existing_command_returns_unchanged() {
        let args = vec![
            "--command".to_string(),
            "bash".to_string(),
            "-c".to_string(),
            "echo test".to_string(),
        ];
        let bash_path = Utf8Path::new("/nix/store/test-bash/bin");
        let result = transform_nix_shell(args.clone(), "zsh", Some(bash_path), Some("/usr/bin/zsh"));

        // Should return original args unchanged when --command is already present
        assert_eq!(result, args);
    }

    #[test]
    fn test_transform_nix_shell_command_with_packages() {
        let args = vec![
            "-p".to_string(),
            "tmux".to_string(),
        ];
        let bash_path = Utf8Path::new("/nix/store/test-bash/bin");
        let result = transform_nix_shell(args, "zsh", Some(bash_path), Some("/usr/bin/zsh"));

        assert_eq!(result.len(), 4);
        assert_eq!(result[0], "--command");
        assert_eq!(result[1], "export PATH=/nix/store/test-bash/bin:$PATH && export SHELL=/usr/bin/zsh && exec zsh");
        assert_eq!(result[2], "-p");
        assert_eq!(result[3], "tmux");
    }
}
