#
# spec file for package odial
#
# Version is filled in by packaging/sources.sh.
#

Name:           odial
Version:        0
Release:        0
Summary:        DialPad driver for ASUS laptops
# The second one is for odial-settings, which contains libraries under Apache-2.0 alone,
# and the third one for the font in it.
License:        GPL-2.0-or-later AND GPL-3.0-or-later AND OFL-1.1
URL:            https://github.com/Akay7/odial
Source0:        %{name}-%{version}.tar.zst
BuildRequires:  cargo >= 1.89
BuildRequires:  cargo-packaging
# For the notices of the libraries
BuildRequires:  python3-base
BuildRequires:  systemd-rpm-macros
BuildRequires:  sysuser-tools
BuildRequires:  zstd
# For the tests
BuildRequires:  dejavu-fonts
BuildRequires:  desktop-file-utils
BuildRequires:  fontconfig
BuildRequires:  udev
# odial-settings loads them when it starts, so rpm does not find out by itself.
Requires:       libwayland-client0
Requires:       libxkbcommon0
# odial-display asks fc-match for the font. Without it, it loads all fonts.
Requires:       fontconfig
ExclusiveArch:  x86_64
%sysusers_requires

%description
Some ASUS touchpads have a dial printed in the corner. odial makes it work: turn
it to scroll or to change the volume or brightness, or give it other functions
for each application. A second program shows the dial on the screen, and a click
on it opens a window to set up the dial menu of each application.

Switch it on for all accounts, then reboot:
systemctl --global enable odial odial-display

%prep
%autosetup

%build
# One by one: together, cargo would give odial-display the features that only
# odial-settings asks for, and with them the system's libwayland-client.
%{cargo_build} -p odial
%{cargo_build} -p odial-display
%{cargo_build} -p odial-settings
packaging/notices.py > THIRD-PARTY.txt
echo 'g odial -' > odial.sysusers
%sysusers_generate_pre odial.sysusers odial odial.conf

%install
install -Dm755 -t %{buildroot}%{_bindir} \
    target/release/odial target/release/odial-display target/release/odial-settings
install -Dm644 -t %{buildroot}%{_userunitdir} dist/odial.service dist/odial-display.service
sed -i 's|^ExecStart=/usr/local/bin/|ExecStart=%{_bindir}/|' %{buildroot}%{_userunitdir}/*.service
install -Dm644 -t %{buildroot}%{_datadir}/applications dist/odial-settings.desktop
sed -i 's|^Exec=/usr/local/bin/|Exec=%{_bindir}/|' %{buildroot}%{_datadir}/applications/*.desktop
install -Dm644 -t %{buildroot}%{_udevrulesdir} dist/70-odial.rules
install -Dm644 odial.sysusers %{buildroot}%{_sysusersdir}/odial.conf
install -d %{buildroot}%{_modulesloaddir}
echo uinput > %{buildroot}%{_modulesloaddir}/odial.conf

%check
%{cargo_test} --workspace
# As it is installed: together with odial-settings, odial would ask the desktop through the
# system's libwayland-client.
%{cargo_test} -p odial --test keystate

%pre -f odial.pre
%systemd_user_pre odial.service odial-display.service

%post
%systemd_user_post odial.service odial-display.service
%udev_rules_update

%preun
%systemd_user_preun odial.service odial-display.service

%postun
%systemd_user_postun odial.service odial-display.service
%udev_rules_update

%files
%license LICENSE LICENSES/*.txt THIRD-PARTY.txt
%doc README.md config/default.toml
# Only this program may open the touchpad and the virtual input device.
%attr(2755,root,odial) %{_bindir}/odial
%{_bindir}/odial-display
%{_bindir}/odial-settings
%{_datadir}/applications/odial-settings.desktop
%{_userunitdir}/odial.service
%{_userunitdir}/odial-display.service
%{_udevrulesdir}/70-odial.rules
%{_sysusersdir}/odial.conf
%{_modulesloaddir}/odial.conf

%changelog
