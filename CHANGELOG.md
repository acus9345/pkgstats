# Changelog

## [Unreleased]

- The hourly snapshot task no longer undoes what you followed, unfollowed or reordered in the open app while it was fetching.
- A `following.json` that can't be read or parsed is no longer replaced by an empty list, history included. A damaged file is kept as `following.damaged-<date>.json`.
- npm packages with capitals in their name open the right package: "JSONStream" showed the numbers of the unrelated "jsonstream".
- When npm or pypistats.org doesn't answer for part of the numbers, the gap shows as "—" or "≥", with a note, and isn't recorded as 0 in the daily history.
- A release tag made only of digits is no longer tracked as a count.

## 0.1.9

- The selected sidebar item has a bar on its left edge, and sidebar rows show an outline when focused with the keyboard.
- Faint text (empty-list notes, times, section headers) is brighter, at least 4.5:1 against the background.
- The FOLLOWED and HISTORY headers line up with the sidebar icons.

## 0.1.8

- Drag to reorder the sidebar menu and followed items.
- Give each followed chart its own ID so duplicate-metric charts stay independent.

## 0.1.7

- New README screenshot. No code changes.

## 0.1.6

- Stat cards are a fixed grid of equal tiles. Followed items show a change badge ("??+2", "No change") and a small trend line from their daily snapshots.
- Long repo descriptions in the items table are cut at the card's edge (full text on hover) instead of widening the page.

## 0.1.5

- The shaded area under download charts stays in place when the top of the curve is scrolled out of view.
- Debug builds (`cargo run`) optimize their libraries, so they're smooth instead of laggy.

## 0.1.4

- Debug builds (`cargo run`) no longer open a console window next to the app. Release builds already didn't.

## 0.1.3

- Title bar keeps the window buttons in place at any width; when the window is narrow, its buttons show icons only (hover for names) so the search box and Go still fit.
- Pages scroll sideways when the window is too narrow, and scroll bars are always visible instead of only on hover.
- Source filters, status messages and result tabs wrap instead of running off the edge.
- The close button's cross is the same size as the minimize and maximize icons.

## 0.1.2

- Download charts now draw the curve through each day's real value. Before, the main line was a trailing 7-day average, which lagged behind spikes and didn't match the numbers. Hovering a day shows its count.

## 0.1.1

- App icon: the exe, taskbar and Alt+Tab now show PkgStats' own icon (rising bars) instead of the default one.

## 0.1.0

First release.

- Look up a **user** or a **package / repo** on GitHub, npm, PyPI and crates.io: followers, stars, packages, download totals and daily download charts.
- Typos and partial names show each site's search results (GitHub, npm, crates.io).
- **Following**: star any report, or enter your username once, to save a snapshot every day and see changes over 1, 7 and 30 days. An optional background task keeps recording while the app is closed.
- **History** of past searches, and a sidebar menu with followed items and recent searches.
- **Add token**: a GitHub token raises GitHub's limits from 60 to 5,000 requests per hour and from 10 to 30 searches per minute. It's stored in Windows Credential Manager.
- Dark dashboard look with smooth charts, a custom title bar, and app colours (Claude by default, plus Blue, Soft yellow, Peach, Rose, Lavender, Sky, Mint, Silver or a custom colour).
