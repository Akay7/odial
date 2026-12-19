#!/bin/sh
# Sends the output of sources.sh to the package `odial` in the OBS home project of
# $OBS_USERNAME, signing in with the private key in $OBS_SSH_KEY.
# Usage: packaging/publish-obs.sh <directory> <version>
set -eu

sources=$(realpath "$1")
version=$2
project=home:$OBS_USERNAME
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

umask 077
printf '%s\n' "$OBS_SSH_KEY" > "$work/key"
export OSC_CONFIG="$work/oscrc"
cat > "$OSC_CONFIG" <<END
[general]
apiurl = ${OBS_APIURL:-https://api.opensuse.org}
[${OBS_APIURL:-https://api.opensuse.org}]
user = $OBS_USERNAME
pass =
sshkey = $work/key
END

osc meta pkg "$project" odial --file - <<END
<package name="odial" project="$project">
  <title>DialPad driver for ASUS laptops</title>
  <description>Makes the dial in the corner of some ASUS touchpads work.</description>
  <url>https://github.com/Akay7/odial</url>
</package>
END

cd "$work"
osc checkout --output-dir package "$project" odial
cd package
rm -f ./*
cp "$sources"/* .
osc addremove
osc commit --message "Version $version"
