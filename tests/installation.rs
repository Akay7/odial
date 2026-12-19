use std::fs;
use std::process::Command;

use odial::config::KNOWN_TOUCHPADS;

/// Must sort before 73-seat-late.rules, which acts on the uaccess tag.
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
fn the_rules_open_the_known_touchpads_and_uinput_and_nothing_else() {
    // Bus 0018 is I2C; the kernel appends an instance number.
    let touchpads: Vec<_> = KNOWN_TOUCHPADS
        .iter()
        .map(|(vendor, product)| format!("0018:{vendor:04X}:{product:04X}.*"))
        .collect();
    let touchpads = touchpads.join("|");
    let expected = [
        format!(
            r#"SUBSYSTEM=="input", KERNEL=="event*", ENV{{ID_INPUT_TOUCHPAD}}=="1", KERNELS=="{touchpads}", TAG+="uaccess""#
        ),
        format!(
            r#"SUBSYSTEM=="hidraw", KERNEL=="hidraw*", KERNELS=="{touchpads}", TAG+="uaccess""#
        ),
        r#"SUBSYSTEM=="misc", KERNEL=="uinput", OPTIONS+="static_node=uinput", TAG+="uaccess""#
            .to_owned(),
    ];
    assert_eq!(lines(RULES), expected);
}

#[test]
fn udev_accepts_the_rules() {
    // `udevadm verify` is missing on some systems and in older versions of systemd.
    let verify = |path: &str| Command::new("udevadm").args(["verify", path]).output();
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
        "ExecStart=%h/.local/bin/odial",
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
