# Design

## Context

See proposal.md for motivation. The rest of the driver consumes the configuration as plain values.

## Goals / Non-Goals

**Goals:** invalid values cannot reach the gesture code; errors are understandable.

**Non-Goals:** live reload, importing Python layouts.

## Decisions

- **Parse, then validate.** serde with `deny_unknown_fields` catches typos; a validation pass checks relations that types do not express. Alternative: validating newtypes everywhere, which is more code for the same result.
- **One `Profile` = a non-empty list of functions.** Direct use is the one-function case, so the gesture code has a single model.
- **`evdev::KeyCode` as the key type**, parsed from `KEY_*`/`BTN_*` names, so names are checked while loading rather than on first use. A few recent kernel keys that the crate does not know yet, such as `KEY_EMOJI_PICKER`, are rejected.
- **Defaults are an embedded TOML file.** It is also the example users copy, and a test keeps it valid.

## Risks / Trade-offs

- [The ProArt geometry came from the 2808:0234 generation] → The Python driver already lists 2808:0357 with it, and `layout` can be overridden.
