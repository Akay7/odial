# Releasing

A version tag publishes a GitHub release and sends the same version to the [openSUSE Build Service](https://build.opensuse.org) (OBS), which builds the package for `zypper`.

## Publish a version

1. Set the new version in every `Cargo.toml`, and in the `odial` dependency of the other crates. Run `cargo check --workspace` so that `Cargo.lock` follows.
2. Commit, push to `main` and wait for the checks. They include the system tests in a virtual machine, `tests/vm/run.sh`.
3. Tag and push the tag:

   ```sh
   git tag v0.2.0
   git push origin v0.2.0
   ```

If the tag does not match the versions, or a check or the package build fails, nothing is published. Try the version check beforehand with `packaging/check-version.sh v0.2.0`.

## Check on the laptop

The system tests simulate the touchpad. What they cannot show needs a short look on a real one before the tag: the light goes on and off, the swipe and the ring feel right, and the pointer stays still while the dial turns.

## The weekly run

Every Monday GitHub runs all checks with the newest Tumbleweed. If they fail, GitHub sends an email to whoever last changed the schedule in `.github/workflows/ci.yml`, provided that email is switched on for "Actions" in their [notification settings](https://github.com/settings/notifications).

Pushes and releases use the last system that passed the system tests. The weekly run keeps it alive. If GitHub has deleted it nevertheless, the next run builds a new one.

GitHub stops weekly runs after 60 days without activity in the repository. Switch them on again on the "Actions" page.

## Set up OBS once

Until this is done, a tag publishes only the GitHub release.

**Everything on OBS is public, including the sources.**

1. Sign in on [build.opensuse.org](https://build.opensuse.org) and create your home project, if OBS offers that.
2. In the home project, open the tab "Repositories" and add "openSUSE Tumbleweed" with the architecture `x86_64`. Do not create a package: the first release does that.
3. Make a key that is used only for this, without a passphrase, because nobody can type it there:

   ```sh
   ssh-keygen -t ed25519 -N '' -C 'odial releases' -f odial-obs
   ```

4. Add the line in `odial-obs.pub` as an SSH public key to your SUSEID account on [id.suse.com](https://id.suse.com), which OBS uses for signing in. OBS itself has no page for keys.
5. Give GitHub the account name and the private key, then delete the key from your computer:

   ```sh
   gh variable set OBS_USERNAME --body '<account>'
   gh secret set OBS_SSH_KEY < odial-obs
   rm odial-obs odial-obs.pub
   ```

The package appears in the OBS project `home:<account>`. README names it in the `zypper` commands.

Whoever has this key can change everything in your OBS account's projects. Remove it from your SUSEID account if it may have leaked.

## The package

- `packaging/odial.spec` is the recipe, `packaging/sources.sh` packs the committed files with all crates, because OBS builds without network.
- `packaging/test-package.sh` installs a built package and checks the access rights, the group, the services, the settings entry, the libraries and the licences. It changes the system, so run it only in a throwaway container.
- `packaging/notices.py` collects the notices of all libraries while the package and the archive are built. It stops the build if a library has no licence text. The crates in the Rust standard library are in `packaging/rust-standard-library.txt`; compare them now and then with `share/doc/rust/COPYRIGHT-library.html` of the Rust toolchain. If a new library brings a font or other files with a licence of their own, add that to `LICENSES` by hand.
- A new program or file needs an entry in the recipe and in that check.
- openSUSE's checks complain that `/usr/bin/odial` gets a group (`permissions-file-setuid-bit`). That is meant to be so, and does not stop the build in a home project. The official distribution accepts it only after a review by the SUSE security team.
