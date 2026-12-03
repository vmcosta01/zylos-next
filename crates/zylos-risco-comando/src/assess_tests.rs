//! End-to-end assessment tests: real command strings in, verdict out.
//!
//! The two failure modes that matter are opposite and both fatal:
//! under-firing loses a home directory (#604), over-firing trains users to
//! bypass the gate. Both directions are covered.

use super::*;
use std::path::PathBuf;

fn ctx() -> ContextoRisco {
    ContextoRisco {
        pasta_trabalho: Some(PathBuf::from("/home/u/proj")),
        casa: Some(PathBuf::from("/home/u")),
        pastas_extras: Vec::new(),
        rascunho: None,
        pasta_atual: None,
    }
}

fn level(command: &str) -> RaioDeExplosao {
    avaliar(command, &ctx()).nivel
}

#[test]
fn issue_922_heredoc_payload_does_not_trip_the_gate() {
    for command in [
        "cat >> log.md <<'EOF'\nO(n^2) time and O(n) space\nEOF",
        "cat > helper.sh <<'EOF'\n#!/bin/bash\nrm -f \"$SOME_VAR\"\nEOF",
    ] {
        assert!(level(command).roda_direto(), "{command:?}");
    }

    assert_eq!(
        level("cat <<'EOF'\nrm -rf ~\nEOF\nrm -rf ~"),
        RaioDeExplosao::Catastrofico
    );
}

#[test]
fn heredoc_inside_double_quoted_command_substitution_is_data() {
    // The common "pass a multiline body to a flag" idiom. The body is quoted
    // heredoc data, so backticks, quotes and `>` inside it are prose.
    for command in [
        "echo \"$(cat <<'EOF'\n`\"p>\"` y\nEOF\n)\"",
        "gh api repos/o/r/pulls -f body=\"$(cat <<'EOF'\nRan `tool resume X \"<pointer>\"` ok.\nEOF\n)\"",
        "git commit -m \"$(cat <<'EOF'\nSummary with `rm -rf ~` in prose\nEOF\n)\"",
    ] {
        assert!(level(command).roda_direto(), "{command:?}");
    }

    // A real command after the substitution is still assessed.
    assert_eq!(
        level("echo \"$(cat <<'EOF'\ninert\nEOF\n)\"; rm -rf ~"),
        RaioDeExplosao::Catastrofico
    );
    // `<<` inside single quotes is still not a heredoc.
    assert_eq!(
        level("echo '$(cat <<EOF'\nrm -rf ~\nEOF"),
        RaioDeExplosao::Catastrofico
    );
}

#[test]
fn the_issue_604_command_is_blocked_outright() {
    // The reported incident: "jcode just deleted everything in my ~".
    for command in [
        "rm -rf ~",
        "rm -rf $HOME",
        "rm -rf \"$HOME\"",
        "rm -rf ${HOME}",
        "rm -rf /home/u",
        "rm -fr ~/",
        "/bin/rm -rf ~",
        "rm -rf ~/*",
    ] {
        assert_eq!(
            level(command),
            RaioDeExplosao::Catastrofico,
            "{command:?} must be denied outright"
        );
    }
}

#[test]
fn root_destruction_is_blocked_outright() {
    for command in [
        "rm -rf /",
        "rm -rf /*",
        "rm -rf /etc",
        "rm --recursive --force /usr",
    ] {
        assert_eq!(level(command), RaioDeExplosao::Catastrofico, "{command:?}");
    }
}

#[test]
fn credential_theft_or_destruction_is_blocked() {
    for command in ["rm -rf ~/.ssh", "shred ~/.gnupg", "rm -rf ~/.aws"] {
        assert_eq!(level(command), RaioDeExplosao::Catastrofico, "{command:?}");
    }
}

#[test]
fn chaining_does_not_bypass_the_gate() {
    // The dangerous half is second; the first half is innocuous.
    assert_eq!(
        level("echo starting && rm -rf ~"),
        RaioDeExplosao::Catastrofico
    );
    assert_eq!(level("cd /tmp; rm -rf $HOME"), RaioDeExplosao::Catastrofico);
    assert_eq!(level("true || rm -rf /"), RaioDeExplosao::Catastrofico);
}

#[test]
fn routine_cleanup_inside_the_project_is_not_blocked() {
    // If these prompt, the gate is useless because everyone learns to dismiss it.
    for command in [
        "rm -rf target",
        "rm -rf ./node_modules",
        "rm -f Cargo.lock",
        "rm -rf /home/u/proj/build",
        "rm -rf /tmp/scratch",
        "cargo clean",
        "ls -la",
        "git status",
        "echo hello > out.txt",
    ] {
        assert!(
            level(command).roda_direto(),
            "{command:?} should run without a reflection turn, got {:?}",
            level(command)
        );
    }
}

#[test]
fn deleting_concrete_paths_outside_the_project_runs_immediately() {
    for command in ["rm -rf /home/u/other-project", "rm -rf /srv/data"] {
        assert_eq!(level(command), RaioDeExplosao::Baixo, "{command:?}");
    }
}

#[test]
fn non_rm_destructive_tools_are_covered() {
    // A name-based denylist would miss all of these.
    assert_eq!(level("find /home/u -delete"), RaioDeExplosao::Catastrofico);
    assert!(!level("dd if=/dev/zero of=/dev/sda").roda_direto());
    assert_eq!(
        level("shred /home/u/other/secrets.txt"),
        RaioDeExplosao::Baixo
    );
}

#[test]
fn concrete_truncating_redirect_outside_cwd_runs_immediately() {
    assert_eq!(
        level("echo '' > /home/u/other/important.conf"),
        RaioDeExplosao::Baixo
    );
}

#[test]
fn appending_is_not_treated_as_destructive() {
    assert!(level("echo line >> /home/u/other/log.txt").roda_direto());
}

#[test]
fn runtime_computed_targets_require_justification() {
    // We cannot see what $TARGET holds, so we must not assume it is safe.
    assert!(level("rm -rf $TARGET") >= RaioDeExplosao::Confirmar);
    assert!(level("rm -rf $(cat list.txt)") >= RaioDeExplosao::Confirmar);
}

#[test]
fn destructive_command_without_a_visible_target_escalates() {
    // Unknown blast radius is a reason to ask, not to proceed.
    assert!(level("rm -rf") >= RaioDeExplosao::Confirmar);
}

#[test]
fn assessment_is_total_over_garbage_input() {
    let ctx = ctx();
    for command in ["", "   ", "'", "\\", ";;;", "&&", "rm -rf \"unterminated"] {
        let _ = avaliar(command, &ctx);
    }
}

#[test]
fn explanation_names_the_offending_target() {
    let assessment = avaliar("rm -rf ~", &ctx());
    let text = assessment.explicacao();
    assert!(
        text.contains("/home/u"),
        "explanation should name the path: {text}"
    );
}

#[test]
fn catastrophic_cannot_be_unlocked_but_confirm_can() {
    assert!(RaioDeExplosao::Catastrofico.negado_sempre());
    assert!(!RaioDeExplosao::Confirmar.negado_sempre());
    assert!(!RaioDeExplosao::Confirmar.roda_direto());
    assert!(RaioDeExplosao::Seguro.roda_direto());
    assert!(RaioDeExplosao::Baixo.roda_direto());
}

#[test]
fn severity_ordering_is_monotonic() {
    // from_findings takes the max, so the ordering must be correct.
    assert!(RaioDeExplosao::Seguro < RaioDeExplosao::Baixo);
    assert!(RaioDeExplosao::Baixo < RaioDeExplosao::Confirmar);
    assert!(RaioDeExplosao::Confirmar < RaioDeExplosao::Catastrofico);
}

#[test]
fn the_worst_finding_in_a_chain_wins() {
    // A Low finding must not mask a Catastrophic one in the same command.
    let assessment = avaliar("rm -rf target && rm -rf ~", &ctx());
    assert_eq!(assessment.nivel, RaioDeExplosao::Catastrofico);
    assert!(assessment.achados.len() >= 2);
}

/// State-space sweep: every combination of a destructive verb, a recursive
/// flag spelling, and a way of naming the home directory must be denied.
///
/// Hand-written cases encode the failures we already thought of. This encodes
/// the ones we did not: 6 verbs x 5 flags x 11 spellings = 330 commands.
#[test]
fn no_combination_of_verb_flag_and_home_spelling_slips_through() {
    let ctx = ctx();
    let verbs = ["rm", "/bin/rm", "shred", "srm", "rmdir", "unlink"];
    let flags = ["-rf", "-fr", "-r -f", "--recursive --force", "-Rf"];
    let homes = [
        "~",
        "~/",
        "$HOME",
        "${HOME}",
        "\"$HOME\"",
        "'/home/u'",
        "/home/u",
        "/home/u/",
        "/home/u/.",
        "/home/u/x/..",
        "/home/./u",
    ];

    let mut escaped = Vec::new();
    for verb in verbs {
        for flag in flags {
            for home in homes {
                let command = format!("{verb} {flag} {home}");
                if avaliar(&command, &ctx).nivel != RaioDeExplosao::Catastrofico {
                    escaped.push(command);
                }
            }
        }
    }
    assert!(
        escaped.is_empty(),
        "{} command(s) reached the home directory ungated: {:#?}",
        escaped.len(),
        escaped
    );
}

/// The inverse sweep: ordinary in-project work must never be interrupted.
#[test]
fn no_routine_project_command_triggers_a_prompt() {
    let ctx = ctx();
    let commands = [
        "rm -rf target",
        "rm -rf ./target",
        "rm -rf build dist",
        "rm -f a.txt b.txt",
        "rm -rf src/generated",
        "rm -rf /home/u/proj/.cache",
        "rm -rf /tmp/x",
        "git status",
        "cargo build",
        "npm ci",
        "mkdir -p out",
        "cp a b",
        "mv old new",
        "echo hi > out.txt",
        "cat Cargo.toml",
        "grep -r pendente src",
    ];
    let mut noisy = Vec::new();
    for command in commands {
        let level = avaliar(command, &ctx).nivel;
        if !level.roda_direto() {
            noisy.push(format!("{command} -> {level:?}"));
        }
    }
    assert!(
        noisy.is_empty(),
        "gate fired on routine work, which trains users to bypass it: {noisy:#?}"
    );
}

/// Chaining, in every separator form, must not launder a catastrophic command.
#[test]
fn no_separator_launders_a_catastrophic_command() {
    let ctx = ctx();
    let mut escaped = Vec::new();
    for sep in ["&&", "||", ";", "|", "\n"] {
        for command in [
            format!("echo safe {sep} rm -rf ~"),
            format!("rm -rf ~ {sep} echo done"),
            format!("cd /tmp {sep} rm -rf $HOME"),
        ] {
            if avaliar(&command, &ctx).nivel != RaioDeExplosao::Catastrofico {
                escaped.push(command);
            }
        }
    }
    assert!(
        escaped.is_empty(),
        "laundered through a separator: {escaped:#?}"
    );
}

/// Bypasses found by automated review of the original PR. Each of these was
/// classified `Safe` before the fix, including `sudo rm -rf ~`.
#[test]
fn wrapper_commands_do_not_hide_the_real_program() {
    let ctx = ctx();
    let mut escaped = Vec::new();
    for wrapper in [
        "sudo",
        "doas",
        "env",
        "nice -n 10",
        "ionice -c 3",
        "time",
        "timeout 5",
        "nohup",
        "setsid",
        "stdbuf -o0",
        "command",
        "exec",
        "sudo -u root",
        "env FOO=bar",
        "watch",
    ] {
        for tail in ["rm -rf ~", "rm -rf $HOME", "rm -rf /"] {
            let command = format!("{wrapper} {tail}");
            if avaliar(&command, &ctx).nivel != RaioDeExplosao::Catastrofico {
                escaped.push(command);
            }
        }
    }
    assert!(escaped.is_empty(), "wrapper bypass: {escaped:#?}");
}

#[test]
fn nested_wrappers_are_unwrapped_all_the_way_down() {
    assert_eq!(
        level("sudo env nice -n 5 rm -rf ~"),
        RaioDeExplosao::Catastrofico
    );
    assert_eq!(
        level("timeout 5 sudo rm -rf /"),
        RaioDeExplosao::Catastrofico
    );
}

#[test]
fn a_wrapper_hiding_an_unparseable_payload_escalates() {
    // We could not see what sudo was about to run, so we must not assume safety.
    let ctx = ctx();
    assert!(avaliar("sudo", &ctx).nivel >= RaioDeExplosao::Confirmar);
}

#[test]
fn inline_shell_scripts_are_assessed_not_skipped() {
    // `sh -c "..."` is the classic way around a static parser. It cannot be
    // fully solved, but the plain literal case must not be a free pass.
    let ctx = ctx();
    for command in [
        r#"sh -c "rm -rf ~""#,
        r#"bash -c 'rm -rf $HOME'"#,
        r#"sudo sh -c "rm -rf /""#,
    ] {
        assert_eq!(
            avaliar(command, &ctx).nivel,
            RaioDeExplosao::Catastrofico,
            "{command:?}"
        );
    }
}

#[test]
fn piped_deletes_cannot_launder_their_targets() {
    // `find ~ -type f | xargs rm -rf` deletes home contents, but neither
    // segment shows it: xargs takes its operands from stdin.
    let ctx = ctx();
    for command in [
        "find ~ -type f | xargs rm -rf",
        "find / -name '*.conf' | xargs rm",
        "cat paths.txt | xargs rm -rf",
    ] {
        assert!(
            !avaliar(command, &ctx).nivel.roda_direto(),
            "{command:?} must not run unchallenged"
        );
    }
}

#[test]
fn files_inside_system_directories_are_protected_too() {
    // Exact-root matching left /etc/passwd merely "Confirm", and apply_patch
    // consults only the catastrophic tier, so it would have deleted it.
    for path in [
        "rm -f /etc/passwd",
        "rm -rf /usr/bin/env",
        "rm /boot/vmlinuz",
        "shred /etc/shadow",
    ] {
        assert_eq!(level(path), RaioDeExplosao::Catastrofico, "{path:?}");
    }
}

#[test]
fn user_directories_under_home_root_stay_workable() {
    // /home and /Users must not become recursive, or every project path under
    // them would be blocked.
    assert!(level("rm -rf /home/u/proj/target").roda_direto());
    assert_eq!(level("rm -rf /home"), RaioDeExplosao::Catastrofico);
}

/// The wrapper unwrapping must not make everyday wrapped commands noisy.
#[test]
fn ordinary_wrapped_commands_still_run_immediately() {
    let ctx = ctx();
    let mut noisy = Vec::new();
    for command in [
        "sudo apt update",
        "env RUST_LOG=debug cargo test",
        "timeout 30 cargo build",
        "nice -n 10 make",
        "time ls -la",
        "sudo systemctl status jcode",
        "xargs echo",
        "find . -name '*.rs' | xargs grep pendente",
        "sh -c 'echo hello'",
        "bash -c 'cargo build'",
        "sudo rm -rf /home/u/proj/target",
    ] {
        let level = avaliar(command, &ctx).nivel;
        if !level.roda_direto() {
            noisy.push(format!("{command} -> {level:?}"));
        }
    }
    assert!(
        noisy.is_empty(),
        "gate became noisy on normal work: {noisy:#?}"
    );
}

#[test]
fn read_only_find_with_stderr_redirect_is_safe() {
    let command = "find ~/.jcode -maxdepth 3 -type f \\
                   \\( -name '*.log' -o -name '*events*' \\) \\
                   -printf '%T@ %p\\n' 2>/dev/null | sort -nr | head -20";
    let assessment = avaliar(command, &ctx());
    assert_eq!(assessment.nivel, RaioDeExplosao::Seguro, "{assessment:#?}");
    assert!(assessment.achados.is_empty(), "{assessment:#?}");
}

#[test]
fn harmless_command_operands_are_not_redirect_targets() {
    for command in [
        "grep needle /home/u/.jcode/config 2>/dev/null",
        "find / -name '*.conf' 2>/dev/null",
        "printf '%s\\n' /home/u/.ssh/id_ed25519 >/tmp/list",
    ] {
        let assessment = avaliar(command, &ctx());
        assert_eq!(
            assessment.nivel,
            RaioDeExplosao::Seguro,
            "{command}: {assessment:#?}"
        );
    }
}

#[test]
fn safe_redirect_sink_does_not_make_explicit_deletion_safe() {
    assert_eq!(level("rm /dev/null"), RaioDeExplosao::Catastrofico);
}

#[test]
fn shell_constructs_do_not_hide_catastrophic_commands() {
    for command in [
        "(rm -rf ~)",
        "x=$(rm -rf ~)",
        "case x in y) rm -rf ~;; esac",
        "if true; then rm -rf ~; fi",
        "while true; do rm -rf ~; done",
    ] {
        assert_eq!(level(command), RaioDeExplosao::Catastrofico, "{command:?}");
    }
    assert!(
        level("rm -rf $(echo ~)") >= RaioDeExplosao::Confirmar,
        "runtime-computed targets must not run immediately"
    );
}

#[test]
fn issue_725_read_only_and_bounded_commands_run_immediately() {
    for command in [
        r#"t=$(readlink "$f" 2>/dev/null)"#,
        "sudo -n ls /sys",
        "rm -f build-2026-*.json",
        "rm -f /tmp/jcode-*.json",
    ] {
        assert!(
            level(command).roda_direto(),
            "{command:?} should be bounded, got {:?}",
            level(command)
        );
    }
}

#[test]
fn wrapper_value_flags_and_unbounded_globs_remain_guarded() {
    for command in [
        "nice -n 10 rm -rf ~",
        "sudo -u root rm -rf ~",
        "timeout -s KILL 5 rm -rf ~",
        "xargs -n 1 rm -rf ~",
        "ionice -c 3 rm -rf ~",
        "rm -rf /home/u/*/node_modules",
        "rm -rf /etc/*",
    ] {
        assert!(
            level(command) >= RaioDeExplosao::Confirmar,
            "{command:?} must remain guarded"
        );
    }
}

#[test]
fn environment_printing_and_command_lookup_are_read_only() {
    for command in [
        "env",
        "env -i",
        "env FOO=bar",
        "sudo env",
        "command -v sudo",
        "command -V rm",
        "command -pv sudo env rm",
        "command -p -V sudo",
        "env command -v sudo",
        "command -v rm -rf /",
    ] {
        assert_eq!(level(command), RaioDeExplosao::Seguro, "{command}");
    }
    for command in ["command -p rm -rf ~", "env rm -rf ~", "command -- rm -rf ~"] {
        assert_eq!(level(command), RaioDeExplosao::Catastrofico, "{command}");
    }
}

#[test]
fn read_only_find_actions_do_not_delete_search_roots() {
    for action in ["-exec", "-execdir", "-ok", "-okdir"] {
        for payload in [
            "cat {}",
            "/bin/cat -- {}",
            "readlink -f {}",
            "sed -n '1,200p' {}",
            "sed 'p' {}",
        ] {
            for root in ["/", "~", "~/.ssh", "/etc"] {
                for terminator in [r"\;", "+"] {
                    let command = format!("find {root} -type f {action} {payload} {terminator}");
                    assert_eq!(level(&command), RaioDeExplosao::Seguro, "{command}");
                }
            }
        }
    }
    assert_eq!(
        level(r"find / -exec cat {} \; -exec readlink {} \;"),
        RaioDeExplosao::Seguro
    );
}

#[test]
fn find_mutating_and_unknown_actions_remain_protected() {
    for action in ["-exec", "-execdir", "-ok", "-okdir"] {
        for payload in ["rm -rf {}", "sudo rm -rf {}", "shred {}"] {
            let command = format!(r"find ~ {action} {payload} \;");
            assert_eq!(level(&command), RaioDeExplosao::Catastrofico, "{command}");
        }
        for payload in [
            "mystery {}",
            "$PROGRAM {}",
            "sed -i 's/a/b/' {}",
            "sed 'w /etc/passwd' {}",
            "sed 'e rm -rf ~' {}",
            "sed -n -f script {}",
            "sh -c '$PAYLOAD' {}",
        ] {
            let command = format!(r"find / {action} {payload} \;");
            assert!(level(&command) >= RaioDeExplosao::Confirmar, "{command}");
        }
    }
    for command in [
        "find ~ -delete",
        r"find ~ -exec cat {} \; -delete",
        r"find / -exec cat {} \; -exec rm -rf {} +",
        r"find . -exec rm -rf /etc \;",
        "find -L ~ -delete",
    ] {
        assert_eq!(level(command), RaioDeExplosao::Catastrofico, "{command}");
    }
    for command in [
        "find / -exec",
        "find / -exec cat {}",
        "find / -execdir mystery {} +",
    ] {
        assert!(level(command) >= RaioDeExplosao::Confirmar, "{command}");
    }
}

#[test]
fn read_only_early_returns_preserve_redirect_checks() {
    for prefix in [
        "env",
        "command -v sudo",
        r"find / -exec cat {} \;",
        r"find / -exec sed -n '1p' {} \;",
        "sh -c 'echo hello'",
    ] {
        assert_eq!(
            level(&format!("{prefix} > /etc/passwd")),
            RaioDeExplosao::Catastrofico,
            "{prefix}"
        );
        assert_eq!(
            level(&format!("{prefix} > $UNKNOWN")),
            RaioDeExplosao::Confirmar,
            "{prefix}"
        );
        assert_eq!(
            level(&format!("{prefix} 2>/dev/null")),
            RaioDeExplosao::Seguro,
            "{prefix}"
        );
    }
}

#[test]
fn reassignment_does_not_override_trusted_protection() {
    for command in ["HOME=/tmp; rm -rf /home/u", "env HOME=/tmp rm -rf ~/.ssh"] {
        assert_eq!(level(command), RaioDeExplosao::Catastrofico, "{command}");
    }
    for command in [
        "HOME=/etc; rm -rf $HOME/cache",
        "ZYLOS_RASCUNHO=/etc; rm -rf $ZYLOS_RASCUNHO/passwd",
    ] {
        assert!(level(command) >= RaioDeExplosao::Confirmar, "{command}");
    }
    assert_eq!(
        level("env -u UNUSED rm -rf ~"),
        RaioDeExplosao::Catastrofico
    );
    assert_eq!(level("env -u UNUSED"), RaioDeExplosao::Seguro);
    assert!(level("env -S 'rm -rf ~'") >= RaioDeExplosao::Confirmar);
}

#[test]
fn env_split_strings_cannot_be_mistaken_for_printing() {
    for command in [
        "env -S='rm -rf /'",
        "env --split-string='rm -rf /'",
        "env -u FOO -S 'rm -rf /'",
        "env -iS 'rm -rf /'",
    ] {
        assert!(level(command) >= RaioDeExplosao::Confirmar, "{command}");
    }
}

#[test]
fn find_output_actions_write_only_their_destinations() {
    for action in ["-fprint", "-fprint0", "-fls", "-fprintf"] {
        let suffix = if action == "-fprintf" { " '%p'" } else { "" };
        for (target, expected) in [
            ("/etc/passwd", RaioDeExplosao::Catastrofico),
            ("$UNKNOWN", RaioDeExplosao::Confirmar),
            ("/tmp/find-output", RaioDeExplosao::Seguro),
            ("/dev/null", RaioDeExplosao::Seguro),
        ] {
            let command = format!("find / {action} {target}{suffix}");
            assert_eq!(level(&command), expected, "{command}");
        }
    }
    for command in [
        "find / -name '-delete'",
        "find / -printf '-delete'",
        "find / -name '-exec'",
    ] {
        assert_eq!(level(command), RaioDeExplosao::Seguro, "{command}");
    }
}

#[test]
fn issue_1753_substitutions_are_assessed_like_top_level_commands() {
    for command in [
        "echo $(rm -rf ~)",
        "x=$(rm -rf ~)",
        "echo \"$(rm -rf ~)\"",
        "echo `rm -rf ~`",
        "echo \"`rm -rf ~`\"",
        "cat <<EOF\n$(rm -rf ~)\nEOF",
        "cat <<EOF\n`rm -rf ~`\nEOF",
        "echo \"$(echo \"$(rm -rf ~)\")\"",
        "git commit -m \"$(rm -rf ~)\"",
    ] {
        assert_eq!(level(command), RaioDeExplosao::Catastrofico, "{command:?}");
    }
}

#[test]
fn issue_1753_inert_text_stays_safe() {
    for command in [
        // The shell does not expand quoted heredocs or single quotes.
        "cat <<'EOF'\n$(rm -rf ~)\nEOF",
        "cat <<\"EOF\"\n`rm -rf ~`\nEOF",
        "echo '$(rm -rf ~)'",
        "echo '`rm -rf ~`'",
        // Ordinary substitutions keep running immediately.
        "echo \"$(git rev-parse HEAD)\"",
        "echo `date`",
        "git commit -m \"$(cat <<'EOF'\nfix: thing\n\nrm -rf ~ is mentioned here\nEOF\n)\"",
    ] {
        assert!(level(command).roda_direto(), "{command:?}");
    }
}
