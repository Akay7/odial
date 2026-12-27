# Releasing

A version tag publishes a GitHub release and sends the same version to the [openSUSE Build Service](https://build.opensuse.org) (OBS), which builds the package for `zypper`. The release has the archive for Linux and the [installer for Windows](#the-installer-for-windows).

## Publish a version

1. Set the new version in every `Cargo.toml`, and in the `odial` dependency of the other crates. Run `cargo check --workspace` so that `Cargo.lock` follows.
2. Commit, push to `main` and wait for the checks. They include the system tests in a virtual machine, `tests/vm/run.sh`, and the check of the installer for Windows. Go through [the list for Windows](#check-on-the-laptop-with-windows) with the installer of that commit.
3. Tag and push the tag:

   ```sh
   git tag v0.2.0
   git push origin v0.2.0
   ```

If the tag does not match the versions, or a check, the package build or the installer for Windows fails, nothing is published, also not for the other system. Try the version check beforehand with `packaging/check-version.sh v0.2.0`.

The first release with the installer: remove the two lines at the beginning of "Windows" in the README, which say that there is none yet.

## Check on the laptop with Linux

The system tests simulate the touchpad. What they cannot show needs a short look on a real one before the tag: the light goes on and off, the swipe and the ring feel right, and the pointer stays still while the dial turns.

## Check on the laptop with Windows

GitHub's computers have no touchpad, no dial of ASUS and nobody who answers a window. So the following is done by hand before a tag, on a ProArt PX13 with the programs of ASUS. Take the installer of the commit from its run on GitHub: "Actions", the run, "Artifacts", `windows-installer`. It is the file that the release publishes.

It needs an administrator, a second account without administrator rights, and a mouse. What is not as described is a reason not to publish.

The service `ASUSDialService` has to run before you begin, so start it again if it was stopped by hand, or restart the computer. Setup notes how it was. If it did not run, uninstalling only sets its start type, and the dial of ASUS comes back after the next restart.

**Installing**

| Do | What must be seen |
|---|---|
| Open Setup as an ordinary user, while the dial of ASUS is on | The warning that the file has no signature, then the question for an administrator, then the offer to switch off the dial of ASUS, which is selected |
| Finish Setup | The last page says how to switch the dial on, and nothing about a problem. **odial settings** is in the Start menu with the icon of odial |
| Look into the Task Manager, "Details", with the columns "User name" and "Elevated" | `odial.exe` twice and `odial-display.exe` once, for you and not elevated |
| Look into **Startup Apps** in the settings of Windows | odial is there, by that name |
| Restart and sign in | odial runs, no terminal opens, and the dial of ASUS does not appear |

**The dial**

| Do | What must be seen |
|---|---|
| Swipe from the corner icon towards the centre, and again | The light and the dial go on, then off, together, each time |
| Hold a finger on the corner icon for two seconds | Nothing |
| Leave the dial on for three minutes without touching it | It is still on |
| Touch the ring, turn, press the centre | The dial appears on the screen, functions are picked and used in both directions, and steps feel even |
| Move a finger beside the dial, and scroll with two fingers | The pointer and the page move as always |
| Turn with the pointer over a button | The pointer stands still until the finger is lifted |
| Use Scroll, Volume and Brightness, and a function that starts a program | Each does what it says, and the shown value is that of Windows |
| Change between two apps with different menus | The dial has the menu of the app in front |
| Drag the dial with the mouse, sign out and in | It is where it was dragged to |
| Switch between the light and the dark mode of Windows | The style "Windows colours" follows at once |

**The settings window**

| Do | What must be seen |
|---|---|
| Click on the dial on the screen | The window opens with the menu of the app in front |
| Change a function without saving | The dial shows it at once, and the saved one again after closing with "Don't save" |
| Minimise the window and click on the dial | The window is back |
| Switch **Start odial when I sign in** off, sign out and in | odial does not run. Switch it on: odial runs at once, and also after signing in again |

**Being away**

| Do | What must be seen |
|---|---|
| Lock the screen with the dial on, turn, and unlock | Nothing happens while it is locked. Afterwards the dial works again if the light is on |
| Let the laptop sleep with the dial on, and wake it | The same |
| Sign out with the dial on | Windows does not wait for odial, and no message appears |
| Switch to the second account without signing out | The dial works there with the standard menus, and it no longer does anything in the first account |
| Open a program as administrator and turn | Nothing happens, and the pointer is free. It works again in the next ordinary window |

**Updating**

| Do | What must be seen |
|---|---|
| Open Setup again while odial runs | No offer about the dial of ASUS. odial runs again at the end |
| The same with the settings window open, without changes, also minimised | The window closes by itself |
| The same with a change that is not saved | The window asks. After "Save", Setup goes on, and the change is there |
| The same, and choose "Cancel" in Setup and in the window | odial still runs, and nothing was replaced. The window still works: a switch moves, and the cross closes it |
| The same with the window open in the second account | Setup says that changes there get lost, and "Cancel" stops it |
| Stop odial with `odial --stop`, then open Setup | odial does not run afterwards, and the last page says why |
| Switch **Start odial when I sign in** off, then open Setup while odial still runs | odial runs again, and the switch is still off |
| Open Setup in the second account, with the password of an administrator | odial runs for that account, and not for the administrator |
| Open Setup with "Run as administrator" | The last page says that odial starts at the next sign-in |
| Switch the start off under **Startup Apps**, as administrator, restart, and switch it on again | odial does not run in any account, and then does again. **odial settings** shows no switch while it is off, but says why, with a button that opens **Startup Apps**. At the bottom of the menus it says that odial does not start |

**Removing**

| Do | What must be seen |
|---|---|
| Uninstall while the dial is on | The light goes off, `C:\Program Files\odial` is gone, and the dial of ASUS works as before, at the latest after signing in again |
| Install again | All menus are there |
| Install without the offer | The dial of ASUS goes on working. odial waits, and **odial settings** says why |
| Uninstall from the second account, with the password of an administrator, while the dial is on | odial is gone. The light may stay on, and a swipe switches it off |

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

## The installer for Windows

The job `windows-installer` runs three scripts for every push to `main` and every pull request, on a computer that GitHub throws away afterwards:

- `packaging/windows/inno-setup.ps1` downloads the version of [Inno Setup](https://jrsoftware.org/isinfo.php) that is named in it, and only runs it if its checksum is right.
- `packaging/windows/build-installer.ps1` builds the programs, with the C library inside, and packs them as `packaging/windows/odial.iss` says. The result is in `target\installer`, with a checksum.
- `packaging/windows/test-installer.ps1` installs, updates and removes odial, with stand-ins for the services of ASUS. **Never run it on a computer that somebody uses.** It refuses everywhere but on GitHub's own computers, and beside another odial or the dial of ASUS.

To build the installer yourself, you need Rust with the MSVC toolchain, Python and Inno Setup. This changes nothing on the computer, except in `target`:

```powershell
powershell -ExecutionPolicy Bypass -File packaging\windows\build-installer.ps1 -Iscc "C:\Program Files (x86)\Inno Setup 6\ISCC.exe"
```

- **Another version of Inno Setup:** download it from its [releases on GitHub](https://github.com/jrsoftware/issrc/releases), look at the signature in the properties of the file, and put version, address and checksum (`Get-FileHash`) into `inno-setup.ps1`. Then read its list of changes for the parts that `odial.iss` uses.
- **`packaging/missing-licences`** has the licence texts of libraries that come without one, so far of `clipboard-win`. The file has the name of the library, and its first line the address of the text. `packaging/notices.py` stops if such a library has a text of its own meanwhile: then delete the file here. It does not notice a file for a library that is not used any more, because each system uses others. So look here when a library goes away.
- **Installing without a window:** `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`. The dial of ASUS stays on then, unless you add `/MERGETASKS=asusdial`. If the installer was started as administrator, odial starts at the next sign-in.
- **The installer has no signature**, so Windows warns about it, and blocks it where Smart App Control is on. The README says so.

## The package

- `packaging/odial.spec` is the recipe, `packaging/sources.sh` packs the committed files with all crates, because OBS builds without network.
- `packaging/test-package.sh` installs a built package and checks the access rights, the group, the services, the settings entry, the libraries and the licences. It changes the system, so run it only in a throwaway container.
- `packaging/notices.py` collects the notices of all libraries while the package and the archive are built. It stops the build if a library has no licence text. The crates in the Rust standard library are in `packaging/rust-standard-library.txt`; compare them now and then with `share/doc/rust/COPYRIGHT-library.html` of the Rust toolchain. If a new library brings a font or other files with a licence of their own, add that to `LICENSES` by hand.
- A new program or file needs an entry in the recipe and in that check. For Windows, it needs one in `packaging/windows/odial.iss` and `packaging/windows/test-installer.ps1`.
- openSUSE's checks complain that `/usr/bin/odial` gets a group (`permissions-file-setuid-bit`). That is meant to be so, and does not stop the build in a home project. The official distribution accepts it only after a review by the SUSE security team.
