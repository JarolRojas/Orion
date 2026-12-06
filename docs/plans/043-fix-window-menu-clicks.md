# Plan 043 — Fix Mouse Clicks Blocked by Card `EventSequenceState::Claimed`

## Goal
Restore mouse clicks on all buttons inside `WindowMenuPopup` (`main_card`, `snap_card`, `workspace_card`) while preserving click-outside dismissal on `backdrop`.

## Root Cause
In `src/ui/window_menu/mod.rs::card()`, attaching a `GestureClick` that calls `gesture.set_state(EventSequenceState::Claimed)` in `connect_pressed` cancels GTK4's internal `GtkGestureClick` on child `Button` widgets on pointer-down, preventing `Button::connect_clicked` (which fires on release) from ever triggering. Because the cards are overlay siblings of `backdrop` inside `gtk4::Overlay` (not descendants of `backdrop`), clicks on any card never propagate to `backdrop` in the first place.

## Exact Files
- `src/ui/window_menu/mod.rs` — remove the `consume` `GestureClick` controller from `card()` (lines 121–126) and remove the now-unused `EventSequenceState` import (line 10).

## Contracts & Behavior
- `card(class: &str) -> Box` keeps `.add_css_class(class)`, `Align::Start` (h/v), and `hexpand`/`vexpand` = `false`, with no `GestureClick` controller attached.
- `backdrop` keeps its `GestureClick` (`set_button(0)`) calling `outside.hide_all()` so clicking anywhere outside visible cards dismisses the menu.
- All `action_button` and `submenu_button` clicks fire `connect_clicked` normally with zero interference.

## Constraints
- Max 210 physical lines; zero `.unwrap()`/`.expect()`/`panic!()` in `src/`.
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, commit `fix(window-menu): remove card click claim that cancelled button clicks`, never push.
