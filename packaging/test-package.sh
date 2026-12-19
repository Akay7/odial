#!/bin/sh
# Installs the given packages and checks what the installation spec promises.
# Changes the system: only for a throwaway openSUSE container, as root.
set -eu

expect() { # what, expected, actual
    if [ "$2" != "$3" ]; then
        echo "FAILED: $1: expected '$2', got '$3'" >&2
        exit 1
    fi
    echo "ok: $1"
}

zypper --non-interactive install --no-recommends --allow-unsigned-rpm "$@"

expect "only odial gets the group" "2755 root:odial 755 root:root 755 root:root" \
    "$(stat -c '%a %U:%G' /usr/bin/odial /usr/bin/odial-display /usr/bin/odial-settings | paste -sd ' ')"
expect "no other file gets a group or user" "/usr/bin/odial" \
    "$(rpm -ql odial | while read -r file; do find "$file" -prune \( -type f -perm /6000 -o ! -user root -o ! -group root \); done)"
expect "no file gets capabilities" "" "$(rpm -q --qf '[%{FILECAPS}]' odial)"
expect "the group has no members" "" "$(getent group odial | cut -d: -f4)"
expect "odial starts from the package" "ExecStart=/usr/bin/odial" \
    "$(grep ^ExecStart= /usr/lib/systemd/user/odial.service)"
expect "the display starts from the package" "ExecStart=/usr/bin/odial-display" \
    "$(grep ^ExecStart= /usr/lib/systemd/user/odial-display.service)"
expect "the settings start from the package" "Exec=/usr/bin/odial-settings" \
    "$(grep ^Exec= /usr/share/applications/odial-settings.desktop)"
expect "the package brings what rpm cannot find out" "fontconfig libwayland-client0 libxkbcommon0" \
    "$(rpm -q --requires odial | grep -xE 'fontconfig|libwayland-client0|libxkbcommon0' | sort | paste -sd ' ')"
expect "the settings find their libraries" "libwayland-client.so.0 libxkbcommon.so.0" \
    "$(ldconfig -p | grep -oE '^\s+(libwayland-client|libxkbcommon)\.so\.0 ' | sort -u | xargs)"
expect "the licences are included" "Apache-2.0.txt GPL-3.0-or-later.txt LICENSE OFL-1.1.txt THIRD-PARTY.txt" \
    "$(rpm -q --licensefiles odial | xargs -n1 basename | LC_ALL=C sort | paste -sd ' ')"
expect "the notices of the libraries are included" "Rust standard library (MIT OR Apache-2.0)" \
    "$(grep -m 1 '^Rust standard library' /usr/share/licenses/odial/THIRD-PARTY.txt)"
expect "uinput is loaded at startup" "uinput" "$(cat /usr/lib/modules-load.d/odial.conf)"
expect "the services are not switched on" "disabled disabled" \
    "$(systemctl --global is-enabled odial odial-display | paste -sd ' ')"
udevadm verify /usr/lib/udev/rules.d/70-odial.rules

version=$(rpm -q --qf '%{VERSION}' odial)
expect "odial runs" "odial $version" "$(odial --version)"
expect "the display runs" "odial-display $version" "$(odial-display --version)"
expect "the settings run" "odial-settings $version" "$(odial-settings --version)"
