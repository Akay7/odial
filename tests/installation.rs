use std::fs;
use std::process::Command;

use odial::config::KNOWN_TOUCHPADS;

/// Must sort after 50-udev-default.rules, which gives input devices to the group `input`.
const RULES: &str = "dist/70-odial.rules";
const SERVICE: &str = "dist/odial.service";

/// The lines that matter, with continued lines joined and spaces made uniform.
fn lines(path: &str) -> Vec<String> {
    let text = fs::read_to_string(path).unwrap().replace("\\\n", " ");
    text.lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect()
}

#[test]
fn the_rules_give_the_known_touchpads_and_uinput_to_the_group_and_nothing_else() {
    // Bus 0018 is I2C; the kernel appends an instance number.
    let touchpads: Vec<_> = KNOWN_TOUCHPADS
        .iter()
        .map(|(vendor, product)| format!("0018:{vendor:04X}:{product:04X}.*"))
        .collect();
    let touchpads = touchpads.join("|");
    let expected = [
        format!(
            r#"SUBSYSTEM=="input", KERNEL=="event*", ENV{{ID_INPUT_TOUCHPAD}}=="1", KERNELS=="{touchpads}", GROUP="odial", MODE="0660""#
        ),
        format!(
            r#"SUBSYSTEM=="hidraw", KERNEL=="hidraw*", KERNELS=="{touchpads}", GROUP="odial", MODE="0660""#
        ),
        r#"SUBSYSTEM=="misc", KERNEL=="uinput", OPTIONS+="static_node=uinput", GROUP="odial", MODE="0660""#
            .to_owned(),
    ];
    assert_eq!(lines(RULES), expected);
}

#[test]
fn udev_accepts_the_rules() {
    // `udevadm verify` is missing on some systems and in older versions of systemd.
    // The group `odial` only exists where odial is installed.
    let verify = |path: &str| {
        Command::new("udevadm").args(["verify", "--resolve-names=never", path]).output()
    };
    match verify("--help") {
        Ok(output) if output.status.success() => {
            let output = verify(RULES).unwrap();
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        }
        _ => eprintln!("skipped: no `udevadm verify`"),
    }
}

#[test]
fn the_service_starts_with_plasma_and_restarts_when_that_can_help() {
    let expected = [
        "[Unit]",
        "Description=DialPad driver for ASUS laptops",
        "PartOf=graphical-session.target",
        "After=graphical-session.target plasma-kwin_wayland.service",
        "StartLimitIntervalSec=120",
        "StartLimitBurst=20",
        "[Service]",
        "ExecStart=/usr/local/bin/odial",
        "ExecReload=/bin/kill -USR1 $MAINPID",
        "Restart=on-failure",
        "RestartSec=3",
        "RestartPreventExitStatus=2",
        "KillMode=process",
        "OOMPolicy=continue",
        "[Install]",
        "WantedBy=graphical-session.target",
    ];
    assert_eq!(lines(SERVICE), expected);
}

#[test]
fn the_display_starts_with_wayland_sessions_and_has_no_extra_rights() {
    let expected = [
        "[Unit]",
        "Description=On-screen dial for odial",
        "ConditionEnvironment=WAYLAND_DISPLAY",
        "PartOf=graphical-session.target",
        "After=graphical-session.target",
        "StartLimitIntervalSec=120",
        "StartLimitBurst=20",
        "[Service]",
        "ExecStart=/usr/local/bin/odial-display",
        "ExecReload=/bin/kill -USR1 $MAINPID",
        "Restart=on-failure",
        "RestartSec=3",
        "RestartPreventExitStatus=2",
        // The display may have started the settings, which must not end with it.
        "KillMode=process",
        "OOMPolicy=continue",
        "NoNewPrivileges=yes",
        "[Install]",
        "WantedBy=graphical-session.target",
    ];
    assert_eq!(lines("dist/odial-display.service"), expected);
}

#[test]
fn the_settings_are_found_among_the_programs() {
    let lines = lines("dist/odial-settings.desktop");
    for line in [
        "[Desktop Entry]",
        "Type=Application",
        "Name=odial settings",
        "Exec=/usr/local/bin/odial-settings",
        "Keywords=dial;dialpad;touchpad;asus;",
        // The same as the application id of the window, so that it gets the right icon.
        "StartupWMClass=odial-settings",
    ] {
        assert!(lines.iter().any(|other| other == line), "{line} is missing in {lines:?}");
    }
    match Command::new("desktop-file-validate").arg("dist/odial-settings.desktop").output() {
        Ok(output) => assert!(output.status.success(), "{output:?}"),
        Err(_) => eprintln!("skipped: no `desktop-file-validate`"),
    }
}
