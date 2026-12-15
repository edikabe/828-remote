use std::process::Command;

fn assert_connection_options(help: &str) {
    for (flag, variable) in [
        ("--host", "MOTU_HOST"),
        ("--port", "MOTU_PORT"),
        ("--serial", "MOTU_SERIAL"),
    ] {
        assert!(
            help.lines()
                .any(|line| line.contains(flag) && line.contains(variable)),
            "{flag}: {help}"
        );
    }
    assert!(
        help.lines()
            .any(|line| line.contains("MOTU_WS_URL") && !line.trim().ends_with("MOTU_WS_URL"))
    );
}

#[test]
fn each_command_has_its_own_help_without_connecting() {
    for command in [
        "interactive",
        "trace",
        "serve",
        "up",
        "down",
        "mute",
        "unmute",
        "toggle-mute",
        "mono-on",
        "mono-off",
        "toggle-mono",
    ] {
        for flag in ["--help", "-h"] {
            let output = Command::new(env!("CARGO_BIN_EXE_remote-828"))
                .args(["--host", "invalid.invalid", command, flag])
                .env(
                    "HOME",
                    std::env::temp_dir().join("remote-828-help-test-no-home"),
                )
                .env("LC_ALL", "en_US.UTF-8")
                .output()
                .unwrap();
            assert!(output.status.success(), "{command} {flag}");
            let help = String::from_utf8(output.stdout).unwrap();
            assert!(help.lines().next().unwrap().contains(command));
            assert!(!help.contains('\u{1b}'));
            assert!(!help.contains("←/→"));
            assert_connection_options(&help);
            if command == "trace" {
                assert!(help.contains("--events"));
            }
            if command == "serve" {
                assert!(help.contains("--log-level"));
            }
            if command == "mono-on" {
                assert!(help.contains("MONITORING"));
                assert!(!help.contains("MONITORS"));
            }
        }
    }
}

#[test]
fn help_is_readable_and_lists_commands_in_each_language() {
    for (lang, heading) in [
        ("en_US", "Commands"),
        ("fr_FR", "Commandes"),
        ("es_ES", "Comandos"),
        ("de_DE", "Befehle"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_remote-828"))
            .arg("--help")
            .env("LC_ALL", format!("{lang}.UTF-8"))
            .env(
                "HOME",
                std::env::temp_dir().join("remote-828-help-test-no-home"),
            )
            .env(
                "XDG_CONFIG_HOME",
                std::env::temp_dir().join("remote-828-help-test-no-config"),
            )
            .output()
            .unwrap();
        assert!(output.status.success());
        let help = String::from_utf8(output.stdout).unwrap();
        assert!(!help.contains('\u{1b}'));
        assert!(help.contains(heading), "{lang}: {help}");
        assert!(!help.contains("←/→"));
        assert_connection_options(&help);
        for command in [
            "interactive",
            "up",
            "down",
            "mute",
            "unmute",
            "toggle-mute",
            "mono-on",
            "mono-off",
            "toggle-mono",
        ] {
            assert!(
                help.lines().any(|line| line
                    .strip_prefix("  ")
                    .is_some_and(|line| line.starts_with(&format!("{command} ")))),
                "{lang}: {command}"
            );
        }
        for item in ["[COMMAND]", "trace", "serve", "toggle-mono", "MOTU_WS_URL"] {
            assert!(help.contains(item), "{lang}: missing {item}");
        }
        assert!(
            help.lines().all(|line| line.chars().count() <= 110),
            "{lang}: {help}"
        );
    }
}
