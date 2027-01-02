# Tasks

The owner wants this built now, in the same folder as `windows-dial-in-apps` and `name-apps`, which others are working on. So the files are shared out with them, and the trial comes together with 4.2.

## 1. Trial

- [x] 1.1 The trial with a menu added by hand was left out. 4.2 and 4.5 with the ready-made menu take its place

## 2. Menu

- [x] 2.1 Failing tests in settings/tests/layouts.rs: the titles for Blender; `hold`, `aim`, `back` and `show` of View; a button that works on both systems; and that it is no letter or digit. `every_function_turns_both_ways_and_has_an_icon` and `no_function_types_text` also have to cover functions with a radial menu. Then View in settings/src/layouts.rs
- [x] 2.2 Failing tests in settings/tests: View is changed and reset, also its `show`, and an older menu for Blender stays as it is and can be reset. Then what is missing, if anything
- [x] 2.3 The icon: `display/icons/view-visible.svg` with its line in `SOURCES.md`, its name in display/src/windows/icons.rs and in display/examples/pictures.rs, and the number of icons in display/tests/icons.rs. Look at it in the drawn pictures

- [x] 2.4 At the edge of the window on Windows: failing tests in tests/windows_wheel.rs with Blender's rule, for places at all edges and corners, short touches, long ways, several screens and other apps. Then src/windows/wheel.rs
- [x] 2.5 A test with a real Blender, tests/blender/view.py, and how to run it in AGENTS.md. See it fail without 2.4

## 3. Documents

- [x] 3.1 README.md: that Blender's menu has View, what a short tap does, and View among the functions to check on other keyboards. docs/features.md: the change
- [x] 3.2 docs/windows-trials.md: View in Blender as added by the settings, on both systems as far as tried

## 4. Checks and review

- [x] 4.1 `cargo fmt --check`, clippy for both systems and `cargo test --workspace` pass
- [x] 4.2 On the PX13 with the owner: add Blender in the settings, or reset its menu, and use View *(on 2 January 2027 with Windows and Blender 5.3.1 from the Microsoft Store: the owner says that it works)*
- [x] 4.3 Independent review done and findings resolved *(Blender from the Microsoft Store needs a change of its own, see the risks in the design)*
- [x] 4.4 Checks and review again with 2.4 and 2.5 *(twelve findings, two of them rare mistakes, all resolved; the test with the real Blender passes after that)*
- [x] 4.5 On the PX13 with the owner: View with the cursor close to the edges of the window *(2 January 2027: the owner says that it works. Which edges and entries were tried, is not known)*
