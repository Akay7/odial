#!/bin/sh
# Tries the odial of this worktree in a virtual machine. Needs no administrator, changes nothing
# on this computer, and can run in several worktrees at the same time.
#
#   tests/vm/run.sh          builds what is missing and runs the tests
#   tests/vm/run.sh --fresh  the same, with the newest openSUSE Tumbleweed
set -eu

fail() {
    echo "tests/vm: $1" >&2
    exit 1
}

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
cache=${ODIAL_VM_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/odial-tests}
results=$root/target/vm

for program in podman qemu-system-x86_64 cargo flock; do
    command -v "$program" > /dev/null || fail "$program is missing"
done
[ -r /dev/kvm ] && [ -w /dev/kvm ] || fail "/dev/kvm is missing or may not be used"

# The system, one for each description. Built in a folder of its own and then renamed, so that a
# run never sees half of it.
description=$(cd "$here" && find Containerfile system -type f -exec sha256sum {} + | sort | sha256sum | cut -c 1-16)
system=$cache/$description
limit=${ODIAL_VM_TIMEOUT:-300}
mkdir -p "$cache" "$results"
run=$(mktemp -d)
new=
machine=
clean_up() {
    if [ -n "$machine" ]; then
        kill "$machine" 2> /dev/null || true
        wait "$machine" 2> /dev/null || true
    fi
    rm -rf "$run" ${new:+"$new"}
}
trap clean_up EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# Every run holds the lock together with the others, and only who builds has it alone.
exec 9> "$cache/lock"
lock() {
    flock --nonblock "$1" 9 || {
        echo "Waiting for another run"
        flock "$1" 9
    }
}
lock --shared
if [ "${1:-}" = --fresh ] || [ ! -d "$system" ]; then
    lock --exclusive
fi
if [ "${1:-}" = --fresh ] || [ ! -d "$system" ]; then
    echo "Building the system"
    [ "${1:-}" != --fresh ] || fresh="--pull=always --no-cache"
    # shellcheck disable=SC2086 # two options
    podman build --quiet --tag odial-tests --iidfile "$run/image" ${fresh:-} "$here" > /dev/null
    image=$(cat "$run/image")
    new=$(mktemp -d "$cache/new.XXXXXX")
    podman run --rm --network=none --security-opt label=disable \
        --mount "type=image,source=$image,destination=/image" --volume "$new:/new" "$image" sh -c '
            cp /image/boot/vmlinuz-test /new/vmlinuz && cp /image/boot/initrd-test /new/initrd &&
            mke2fs -q -t ext4 -L odial-tests -d /image /new/disk 4G && chmod a+r /new/*'
    rm -rf "$system"
    mv "$new" "$system"
    new=
    # Systems that nobody has used for two weeks, such as those of older versions.
    find "$cache" -mindepth 1 -maxdepth 1 -type d -mtime +14 -regextype posix-extended \
        -regex '.*/([0-9a-f]{16}|new\.[A-Za-z0-9]{6})' -exec rm -rf {} +
    podman image prune --force --filter label=odial-tests > /dev/null
fi
lock --shared
touch "$system"

echo "Building odial"
cd "$root"
# One by one, for the same reason as in packaging/odial.spec
for package in odial odial-display odial-settings; do
    cargo build --quiet --release --locked -p "$package"
done
cargo build --quiet --release --locked -p odial --example uinput_reuse

target=${CARGO_TARGET_DIR:-$root/target}/release
# The machine gives up earlier than this script, so that it can still tell what happened.
echo $((limit * 4 / 5)) > "$run/limit"
tar -cf "$run/programs" \
    -C "$run" limit \
    -C "$here" inside \
    -C "$root" dist config \
    -C "$target" odial odial-display odial-settings -C "$target/examples" uinput_reuse

echo "Starting the machine"
mkdir "$run/results"
: > "$run/results/tests.log"
# When a test asks for a picture, it waits a moment for it.
tail --pid=$$ -n +1 -f "$run/results/tests.log" 2> /dev/null | sed -u 's|\r$||' | while read -r word name; do
    [ "$word" != PICTURE ] || "$here/picture.py" "$run/qmp" "$run/results/${name:-screen}.png" || true
done &
# The disks stay as they are: what the machine writes goes to a file that qemu deletes.
TMPDIR=$run timeout --foreground --kill-after=5 "$limit" qemu-system-x86_64 \
    -machine q35,accel=kvm -cpu host -smp 2 -m 2G -no-reboot -nodefaults -display none -nic none \
    -device virtio-gpu-pci -device virtio-rng-pci \
    -kernel "$system/vmlinuz" -initrd "$system/initrd" \
    -append "root=/dev/vda rw console=ttyS0 quiet" \
    -drive "file=$system/disk,format=raw,if=virtio,snapshot=on" \
    -drive "file=$run/programs,format=raw,if=virtio,readonly=on" \
    -serial "file:$run/results/console.log" -serial "file:$run/results/tests.log" \
    -serial "file:$run/results/journal.log" \
    -qmp "unix:$run/qmp,server=on,wait=off" < /dev/null &
machine=$!
status=0
wait "$machine" || status=$?
machine=

tr -d '\r' < "$run/results/tests.log" | sed '/^exit /d'
rm -rf "$results"
cp -r "$run/results" "$results"
[ "$status" -eq 0 ] || fail "the machine did not finish (status $status), see $results"
grep -q '^exit 0' "$run/results/tests.log" || fail "the tests failed, see $results"
