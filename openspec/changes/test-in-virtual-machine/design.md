# Design

## Context

The tests run on openSUSE Tumbleweed, as on the laptop and in the package. GitHub's Linux machines are Ubuntu; for public repositories they are free and have 4 processors, 16 GB of memory and little free disk space.

## Goals / Non-Goals

**Goals:** the same command locally and on GitHub; no `sudo`; one run does not affect another.

**Non-Goals:** the real touchpad and its light; other desktops; replacing the tests of `cargo test`; updating from an older package.

## Decisions

- **A virtual machine, not a container.** Containers share the kernel, so their virtual devices would appear on the desktop of the computer. A machine also has its own login manager, which odial asks who is at the screen.
- **The system is described by one container file and turned into a disk image.** `podman` builds it from the same Tumbleweed container as the package job, with a kernel, KWin and the libraries, and without `sudo`. QEMU starts the kernel directly.
  - Alternative: a ready-made cloud image. It would have to be changed at the first start of every run, and brings a reduced kernel.
- **The image is shared and read-only. Each run writes to a temporary layer of its own** and gets the programs of its worktree as a second, read-only disk. No fixed ports or names, so runs do not meet. The image is kept in the user's cache folder, and on GitHub in the cache of the workflow.
- **The touchpad is simulated with `uhid`,** using the report descriptor of the real one. So the kernel's own driver, the udev rules, `hidraw` and the light all take part.
  - Alternative: `uinput`. It is simpler, but has no `hidraw`, so no light, and the udev rules would not match.
- **KWin runs in a normal login session on a virtual graphics card,** not with `--virtual`, which has no input devices. Without them, holding the pointer and clicking on the dial could not be tested.
- **Results come from facts, not from comparing whole pictures:** the keys that arrive, the state of the services and the light, and KWin's own order of the windows. Pictures are taken by QEMU from outside and serve to find the cause.
- **On GitHub it is a job of its own in `ci.yml`,** which the release workflow already waits for. It allows itself the use of `/dev/kvm` as GitHub describes for Android emulators.
- **A weekly run builds the image anew, and stores it only if the tests pass.** Pushes and releases take the stored one, so they fail because of odial and not because of Tumbleweed. A changed description of the image also builds a new one.
- **GitHub's own email is the notification.** It goes to the person who last changed the schedule, if "Actions" is on in their GitHub notification settings. Nothing else has to be set up, and no secret is needed.

## Risks / Trade-offs

- It is not yet tried whether the kernel accepts the simulated touchpad as the real one, and whether KWin runs on the virtual graphics card without a real one. → Tasks 1.2 and 1.3 check that first. The `/dev/uinput` test does not depend on either.
- A release can pass although the newest Tumbleweed breaks odial. → The weekly run has told the owner. The log names the versions.
- GitHub deletes a stored image that nobody has used for a week, or if space is short. → The weekly run also reads the old one, which counts as use. If it is gone nevertheless, the next run builds a new one, and can then fail because of Tumbleweed.
- GitHub stops weekly runs in a public repository after 60 days without activity. → They have to be switched on again on the "Actions" page. docs/releasing.md says so.
- Timing differs in a machine, above all on GitHub. → Tests wait for a state with a generous limit instead of sleeping.
- The checks take longer. → The job runs beside the others, and the image comes from the cache.
- GitHub does not promise nested virtualisation. → Without it the job fails visibly; it is never skipped.
