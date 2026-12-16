# Eitan's Logbook: spec

Status: design done, build not started. Updated 2026-10-04.

Personal blog. One author: Eitan. Visitors read. Only Eitan writes.

Notation: **[decided]** = agreed. **[verified 2026-10-04]** = checked against docs or a live request. **[build-check]** = checked with real code during the build.

## 1. Goals

- 1998 desktop look. Easy to read.
- Markdown posts. Split editor: markdown left, live preview right.
- Three post states: draft, private, public.
- Native web components. No framework.
- The site comes back on a new server in about 10 minutes, from one bucket and one secret.
- High test bar, with formal proofs of the access rules.

## 2. Files

| Path | Content |
|---|---|
| `designs/logbook.html` | Chosen design, working mockup |
| `designs/components.js` | Mockup components and sample data |

Repo: https://github.com/eserilev/blog (public). Default branch: `master`.

Mockup online: https://claude.ai/artifact/LmzY8m7y3TToGKU9RzwLqQ

The mockup is a design reference only. It uses inline scripts, Google Fonts, hash views, and unescaped `innerHTML`. The real build has none of these (sections 5, 6.9).

## 3. Design

### 3.1 Concept

A Windows 98 desktop. One browser window holds the site. The chrome carries the 90s look. The page inside stays quiet.

Chrome, all kept:

- Title bar: minimize, maximize, close.
- Menu bar: File, Edit, View, Go, Bookmarks, Help. Decoration only.
- Toolbar: Back, Home, Latest, Compose (owner only), Print.
- Location bar: shows a path, for example `file:///home/eitan/www/index.html`.
- Status bar.
- Taskbar: Start (opens the Start menu, 11.3), one button per view, clock.
- Teal desktop.

No "Netscape" text anywhere. The window title is the page name.

### 3.2 Logo

- Black square, 46 × 46 px, toolbar top right.
- White serif "E" over two waves (white front, gray back).
- Waves move on hover and for 1.4 s after each view change. No motion with `prefers-reduced-motion`.
- 16 px version in the title bar.
- Status: first draft.

### 3.3 Header

- Title: **Eitan's Logbook** by default. Tinos bold, 44–68 px, raised gray shadow.
- Under it, the subtitle: "SOFTWARE ENGINEERING · GAMING · RANDOM FUN" by default. Spaced monospace capitals, navy.
- 6 px navy-to-blue bar, same gradient as the title bar.
- Tagline: "An Ethereum core developer keeps notes on protocol work, Rust, and the time between." by default.
- The owner edits the title, subtitle, tagline, and intro (4.9).

### 3.4 Colors

| Token | Value | Use |
|---|---|---|
| `--desk` | `#008080` | Desktop |
| `--chrome` | `#c0c0c0` | Window chrome, buttons |
| `--title-a` → `--title-b` | `#000080` → `#1084d0` | Title bars, header bar |
| `--page` | `#ffffff` | Page |
| `--text` | `#1a1a1a` | Text, headings |
| `--muted` | `#5c5c5c` | Dates, summaries |
| `--rule` | `#c8c8c8` | Lines |
| `--link` | `#0000cc` | Links, underlined |
| `--navy` | `#000060` | Sidebar. The only accent. |
| LCD | `#38ff38` on `#0a1a0a` | Counter and surf report only |

The Win98 look is the light mode. Dark mode is MS-DOS mode (11.1), not a dark Win98.

### 3.5 Type

All fonts are self-hosted in `static/fonts/`. No request goes to Google.

| Role | Font | Fallback |
|---|---|---|
| Headings | Tinos | Times New Roman, serif |
| Body | Verdana | DejaVu Sans, Geneva, sans-serif |
| Chrome | Tahoma | Segoe UI, DejaVu Sans, sans-serif |
| Code, dates, paths | Cousine | Courier New, monospace |
| LCD | VT323 | Courier New, monospace |

Body 15–15.5 px, line height 1.65–1.75, max about 68 characters per line.

### 3.6 Home page

Sidebar (navy):

1. Site: Home, Latest post, Compose (owner only), RSS feed. Site Settings, Topics, and Passkeys are on the Compose page. There is no About page (removed 2026-10-05).
2. Topics: the owner's list (4.2). The server writes the links into the page.
3. Find me: GitHub (`github.com/eserilev`) and X (`x.com/0xUncleBill`), with small white icons. No Discord for now.
4. Visitors: green LCD counter.

Main column:

1. Header (3.3).
2. Intro: markdown that the owner edits (4.9).
3. Writing: table of public posts. Columns: Date (M/D/YY), Title + one-line summary, Topic, Length. Small navy "NEW" label on new posts. No blink.
4. Now box (4.4) and Surf Report window (4.5), side by side.
5. Footer: "© <year> Eitan Seri-Levi" (6.16), last updated, "Best viewed at 800 × 600", Sign in / Sign out.

Below 860 px: the sidebar goes below the content, so the posts come first. Editor panes stack.

### 3.7 Post page

- Breadcrumbs: Home › Topic.
- Title (Tinos), then the byline: date, reading time, "by Eitan Seri-Levi" (6.16).
- Thin black rules above and below the body.
- Code blocks: black, light gray text, first line `C:\> type example.rust`.
- Quotes: gray left border, gray italic.

### 3.8 Editor (owner only)

- Left window: "<slug>.md - Notepad". Markdown textarea. Toolbar: Bold, Italic, H2, List, Code, Link.
- Right window: "Preview". Status line: "Document: Done · N words · M min read".
- `*` in the Notepad title when unsaved.
- Preview scroll follows the textarea. Tab inserts four spaces.
- Publish dialog: state choice (Draft, Private, Public). Buttons: Save, Publish.
- Result message box:
  - Public: "Post published. Anyone can read it now."
  - Private: "Saved as private. Only you can see this post."
  - Draft: "Draft saved."
  - Conflict: "This post changed on another device. Reload to see the newer version."

### 3.9 Accessibility

- Every control works with the keyboard. Focus is always visible.
- Decorative chrome (menu bar, disabled buttons, window controls) has `aria-hidden="true"` and no tab stop.
- Real landmarks: `header`, `nav`, `main`, `footer`.
- Contrast: body text and links meet WCAG AA.
- Message boxes use `role="status"`.

## 4. Features

### 4.1 Post states [decided]

| State | Who sees it | In RSS and export | Notes |
|---|---|---|---|
| `draft` | Owner | No | Work in progress |
| `private` | Owner | No | Finished, kept to self |
| `public` | Everyone | Yes | Published |

One field, `state`. No other flag controls visibility.

`published_at` is set on the first change to `public`. It does not change later.

### 4.2 Post fields

| Field | Type | Notes |
|---|---|---|
| `id` | integer (u64) | Stable |
| `slug` | string | Set on create. Never changes (4.3). |
| `title` | string | |
| `summary` | string | One line |
| `topic` | string | Topic slug. Must exist in `topics` (see below). |
| `tags` | string[] | |
| `body_md` | markdown | |
| `body_html` | HTML | Rendered and sanitized at save time |
| `word_count` | integer | Server computes |
| `state` | enum | 4.1 |
| `version` | integer | Goes up by 1 on each save (6.4) |
| `published_at` | timestamp or null | |
| `updated_at` | timestamp | |

Reading time: `max(1, ceil(words / 220))` minutes.

**Topics.** The owner manages the list in Compose → Topics. Defaults: Ethereum, Rust, Surf, Snowboarding, Jiu jitsu, Classic WoW.

- Each topic has a slug, a name, and a position. The slug comes from the name when the topic is made (`make_slug`). The URL `/topics/<slug>` never changes, so a rename keeps old links working.
- Add: a name of 1–40 characters with at least one ASCII letter or digit. A slug that exists → 409. At most 30 topics.
- Rename and order: one save with every topic once. Any other set → 400.
- Delete: refused (409) while posts use the topic, and for the last topic.
- A new post gets the first topic.

### 4.3 Slugs

- Follows the title while the post has never been public. Frozen on the first publish: a later title change does not change it. Old links never break, because no public link exists before the first publish.
- Rules: `a-z`, `0-9`, `-`. 1–80 bytes. No `-` at either end. No `--`.
- A title with no ASCII letters or digits (for example, Hebrew) gets `post-<id>`.
- If the slug is already taken, the new post gets `post-<id>`.
- An apostrophe is dropped, not turned into `-` (`client's` → `clients`).

### 4.4 Now box

- Short markdown list, at most 5,000 characters. Owner edits in place (Edit, Save, Cancel). One owner, so the last save wins (no version check).
- Shows "Updated <date>".
- Content: placeholder until Eitan supplies it.

### 4.5 Surf report [decided]

One spot: **Redondo Beach, CA**. All data from NOAA. Public domain. No API key.

Win98 window "Surf Report - Redondo Beach". LCD readouts and a tide chart. No rating text.

| Readout | Source | Endpoint | Unit shown |
|---|---|---|---|
| Swell height, period, direction | NDBC buoy **46221**, Santa Monica Bay (33.860 N, 118.641 W) | `https://www.ndbc.noaa.gov/data/realtime2/46221.spec` (`SwH`, `SwP`, `SwD`) | ft, s, compass |
| Combined wave height | same buoy | `.../46221.txt` (`WVHT`) | ft |
| Water temperature | same buoy | `.../46221.txt` (`WTMP`) | °F and °C |
| Wind speed, direction | NWS station **KTOA**, Torrance airport (about 4 mi inland) | `https://api.weather.gov/stations/KTOA/observations/latest` | kt, compass |
| Tide highs and lows | NOAA CO-OPS station **9410738**, King Harbor | `https://api.tidesandcurrents.noaa.gov/api/prod/datagetter?product=predictions&station=9410738&interval=hilo&datum=MLLW&units=english&time_zone=lst_ldt&format=json&application=logbook` | ft, local time |

[verified 2026-10-04] by live requests:

- 46221 is a wave buoy. It has **no wind data** (`MM`). Wind comes from KTOA.
- 9410738 gives **high and low predictions only**. `interval=h` returns an error. The chart draws a cosine curve between the highs and lows. This is the standard method for this kind of station.
- The NWS API needs a `User-Agent` header with contact info. NWS gives wind in km/h. The server converts it to knots.
- NDBC files are plain text, newest row first. `MM` = missing. Units are metric (m, m/s, °C). The server converts them.

Rules:

- The server fetches every 30 min and caches. The page calls only `/api/surf`.
- Each readout shows its own observation time. A readout older than 3 h is grayed out with "stale".
- If one source fails, the others still show.
- Attribution line: "Data: NOAA NDBC, NWS, CO-OPS".
- Rating, in `surf.rs` with unit tests: swell under 1 ft → "Flat."; onshore wind of 12 kt or more → "Blown out."; under 2 ft → "Small."; period of 12 s or more with offshore or light (< 6 kt) wind → "Good."; else "Fair."
- Offshore for Redondo = wind from 30° to 150° (the land side).
- Tides: `begin_date` = yesterday (UTC), `range=72`. (`range` alone counts back from now, not ahead.)
- A failed source keeps its last good value. `LOGBOOK_SURF=off` turns the fetch off (tests).
- Parser tests use real responses saved in `tests/fixtures/noaa/`, including a station report with `null` wind.

### 4.6 Owner access

In the page:

- Guests see no Compose, no Notepad, no Now Edit button.
- `/write` shows nothing without a session.
- Footer "Sign in" opens a Win98 Sign In dialog. Fixed user name `eitan`.
- Signed in: editor controls appear, status bar shows "Signed in as eitan".

On the server (the real protection): section 6.6.

### 4.7 RSS

- `/feed.xml`, public posts only.
- `guid` = `logbook-post-<id>`, `isPermaLink="false"`.
- Item date = `published_at`.
- Absolute URLs for links and `/media/` images.
- Built on each request from the current public posts, so it is never stale. `Cache-Control: public, max-age=300`.
- Each item has the summary as `description` and the full HTML as `content:encoded`.
- Each item has `dc:creator` = the author name (6.16). RSS `<author>` needs an email address, so the feed does not use it.
- `<link rel="alternate" type="application/rss+xml">` in `index.html`.
- Status: proposed. Eitan has not decided.

### 4.8 Visitor counter

- Counts unique visitors per UTC day, not page loads. A refresh does not count again. No cookies. No IPs stored.
- A visitor = the first page load (`/`, `/posts/*`, `/topics/*`, and the other page routes) of one client IP and user agent on one day. The user agent must not be empty and must not look like a bot or tool (`bot`, `crawl`, `spider`, `curl`, `wget`, `python`, `feed`, `headless`, and similar). API calls do not count.
- The server keeps only `SHA-256(daily salt, IP, user agent)`, truncated to 16 bytes, in memory for the current day. At the next UTC day it drops all hashes and makes a new random salt, so no day links to another. At most 100,000 hashes per day; above that, every visitor counts.
- The client IP follows the trusted-proxy rule (6.6), so a visitor cannot pick an IP to count again.
- A restart empties the list, so a visitor can count twice on the day of a deploy.
- Daily totals are flushed to SQLite (`visits`) once per minute. Migration 0003 reset the count to zero on 2026-10-05, when the rule changed from page loads to visitors.

### 4.9 Title section

The owner edits the title section in Compose → Site Settings. One row in `site`.

| Field | Limit | Used in |
|---|---|---|
| `title` | 1–80 characters | Masthead, window title, `<title>`, `og:site_name`, RSS title |
| `subtitle` | 0–120 | Masthead |
| `tagline` | 0–300 | Masthead, default `<meta name="description">`, RSS description |
| `intro_md` | 0–5,000, markdown | Home page intro, through the markdown pipeline (6.7) |

- The server fills these values and the topic list into `index.html` on each page load. Text is escaped. So the page needs no extra request and has no flash of old text.
- One owner, so the last save wins.

### 4.10 Video embeds [built]

A post can show a YouTube video. The owner does not host video files. Designs: the "Video embed" canvas, artboards Player (Win98), Phone, and Terminal (MS-DOS). The TV design is rejected.

**Markdown.** A fenced block with the info string `video`:

````
```video
https://www.youtube.com/watch?v=<id>
Bend on the GPU demo
```
````

- Line 1 is a YouTube address in one of these forms: `https://www.youtube.com/watch?v=<id>`, `https://youtube.com/watch?v=<id>`, `https://m.youtube.com/watch?v=<id>`, `https://youtu.be/<id>`, `https://www.youtube.com/shorts/<id>`, or `https://youtube.com/shorts/<id>`.
- `<id>` is 11 bytes of `A-Z a-z 0-9 _ -`. After the ID, the address ends, or it goes on with `?`, `&`, or `#`.
- Line 2 is the title. It is optional: at most 200 characters, no control characters.
- Blank lines do not count. Any other block (another address, a third line, a long title) stays a plain code block.

**HTML.** `render()` (6.7) turns a valid block into one neutral element. The ID comes from `logbook-core` (`youtube_id`, T18). Only the ID goes into the output, never the rest of the address. The title is escaped.

```html
<video-embed data-id="<id>" data-title="..."><p><a href="https://www.youtube.com/watch?v=<id>">title</a></p></video-embed>
```

The ammonia allow-list accepts `video-embed` with `data-id` and `data-title` only, and `data-id` must be an ID. Without scripts (for example, in an RSS reader), the embed is a link.

**Component.** `<video-embed>` (`static/js/video.js`, `static/css/video.css`) replaces the link with the skin of the view that holds it. The view follows `<html data-mode>`: the Win98 page in `general` (and the editor in every mode), the MS-DOS screen in `night`, and the phone screen in `phone`. Each view holds its own copy of the post. So a mode change shows another copy of the embed, in its own skin. A video that plays in the hidden copy pauses.

**The player.** Nothing from YouTube loads before the reader clicks play. No poster comes from `i.ytimg.com`: the skin shows its own pre-play screen. The first click adds the frame, and the frame plays at once:

```html
<iframe src="https://www.youtube-nocookie.com/embed/<id>?enablejsapi=1&controls=0&playsinline=1&autoplay=1&rel=0&origin=<site origin>"
  allow="autoplay; encrypted-media; fullscreen; picture-in-picture" allowfullscreen
  sandbox="allow-scripts allow-same-origin allow-presentation allow-popups">
```

- The page loads no YouTube script (`iframe_api`). The skin talks to the frame with `postMessage` only.
- First, the skin sends `{"event":"listening"}` every 250 ms, until the player answers. Without an answer in 10 s, the skin removes the frame and shows the pre-play screen.
- Before the answer, the player cannot take a command, and it plays when it answers. So Pause, Stop, or a mode change before the answer removes the frame. A volume change before the answer goes to the player with the answer.
- One video plays at a time. When an embed starts to play, the other embeds pause.
- Commands: `{"event":"command","func":"playVideo"}`, and `pauseVideo`, `seekTo` (seconds), `setVolume`, `mute`, and `unMute`.
- The player sends `infoDelivery` messages. The skin reads only numbers from them: `currentTime`, `duration`, `playerState`, `volume`, and `muted`.
- The skin accepts a message only if its origin is `https://www.youtube-nocookie.com` and its source is the frame of that embed.
- Before the player gives a duration, the time shows `--:--`.
- YouTube needs the origin in the `Referer` header. The frame request uses the policy of the page header, `strict-origin-when-cross-origin` (6.9), so the frame has no `referrerpolicy` attribute.

**Skins.**

- **general: Media Player.** A small Win98 window: the title bar "Media Player - <title>" with _ □ ×, a menu row, a black 16:9 screen, and a sunken seek trough with a raised thumb (a real range input). Then raised pixel buttons: Play, Pause, Stop, Go to the start, Back 10 s, Forward 10 s, Go to the end. Then a volume icon and a slider. The sunken status bar shows Playing, Paused, or Stopped, then `00:42 / 03:15`, then Stereo (Muted when the sound is off).
  - The window controls and the menu row are decoration: `aria-hidden`, no behavior.
  - One video has no previous or next track. So these two buttons go to the start and to the end of the video.
  - Before play, the screen shows a pixel ▶ and "Click ▶ to play", with the length when it is known. Stop and the end of the video show this screen again.
  - After the click, the focus moves from the start button to Pause.
- **night: PLAY.EXE.** A double-border box with the title `PLAY.EXE ─ <NAME>`. Before play, a `► PRESS ENTER` box-drawing frame shows `YOUTUBE` and the length.
  - The frame is cross-origin, so the page cannot read its pixels, and ASCII art is not possible. Text mode replaces it, on by default: grayscale with high contrast, scanlines, and a coarse grid of 80 × 25 character cells over the picture. The grid and the scanlines are CSS on a layer with `pointer-events: none`.
  - `[A]` turns text mode off (grayscale only) and on.
  - The status line is `► PLAY  00:42 / 03:15  [████░░░░…]`. It is drawn text (`aria-hidden`). A visually hidden live region gives screen readers the state: Playing, Paused, or Stopped.
  - Keys: `[ENTER] Play/Pause`, `[ESC] Stop`, `[A] Text mode`, `[F] Full screen`. They work by click, and by keyboard while the focus is in the player. No key listener is on the page, so the prompt keeps its keys.
  - A slow roll band moves down the screen while the video plays.
- **phone: the LCD player.** An inverted header "► VIDEO  3:15", a 16:9 screen with a 3 px ink border, and a ▶ box before play. Then a 12-block progress bar, the time line with PLAY, PAUSE, or STOP, and four 48 px keys: `◀◀ 10s`, Play/Pause, LCD, and FULL.
  - The LCD tint is on by default. The frame gets `grayscale(1) contrast(1.3)`, and a layer with the LCD color lies over it with `mix-blend-mode: multiply` and `pointer-events: none`. The LCD key turns the tint off and on. The tint is the same in Chromium and WebKit.
  - FULL opens the frame in full screen, in full color. A tap on the picture goes to the YouTube player, so full screen needs its own key.

**CSP.** One new directive: `frame-src https://www.youtube-nocookie.com` (6.9). `script-src` and the other directives do not change.

**Accessibility.** The controls are real buttons. Icon buttons have `aria-label`. The phone keys are 48 px. The focus is always visible. The MS-DOS screen is a focusable group, and its name lists the keys. The Win98 state cell is `aria-live="polite"`. With `prefers-reduced-motion`, the roll band does not show. The video still plays.

## 5. Front end

Native custom elements, light DOM.

| Element | Job |
|---|---|
| `<blog-app>` | Path router (History API). Maps `/`, `/posts/{slug}`, `/topics/{topic}`, `/write`, `/write/{id}` to views. It replaces `/about` with `/` (`history.replaceState`), so old links open the home page. Intercepts same-origin link clicks. Fires `viewchange`. |
| `<post-list>` | Fetches a list API. Stamps its `<template>` per post, with `textContent` only. |
| `<post-view>` | Fetches one post. Puts `body_html` into the page. |
| `<now-box>` | Shows the Now box. Owner: edit and save. |
| `<surf-report>` | Fetches `/api/surf`. |
| `<md-editor>` | Textarea, WASM preview, toolbar, word count, state choice, Save and Publish, message box. |
| `<sign-in>` | Passkey dialog. |
| `<dos-shell>` | MS-DOS mode (11.1): the prompt, the commands, and the F-key bar. Follows the router. |
| `<phone-shell>` | Phone mode (11.8): standby, menu, lists, reading, Snake, and softkeys. Follows the router. |
| `<start-menu>` | The Win98 Start menu, the Shut Down dialog, and the end screen (11.3). |
| `<video-embed>` | A YouTube video in a post (4.10): the skin of the view, and the player frame after the click, driven by `postMessage`. |

Rules:

- **Only `body_html` goes into `innerHTML`.** It is sanitized on the server. Everything else uses `textContent` or `setAttribute`.
- No inline scripts or inline event handlers (CSP, 6.9).
- `GET /api/me` decides if owner controls show. Hidden controls are not security.

Preview: the same Rust `render()` as the server (comrak, syntect, ammonia), compiled to WASM. Loaded on `/write` only. Its output is sanitized, so it is safe in `innerHTML`. syntect uses the `fancy-regex` feature on both sides, so outputs match. [build-check done] Size: 2.8 MB, 1.1 MB gzipped (mostly syntect's syntax data). The first render takes about 80 ms; later renders about 1 ms per post. Only the owner loads it.

The WASM interface is three exported functions (`buf_alloc`, `buf_free`, `render`), no bindings generator. This small shim in `editor-wasm` is the only `unsafe` code in the project (7.1).

### 5.1 Layout rules

The site uses CSS Grid and Flexbox only. These rules apply to all three modes:

- **No sideways page scroll.** The page is never wider than the screen. Wide content scrolls inside its own box.
- **Long content in a grid or flex child.** Use `minmax(0, 1fr)` for the column and `min-width: 0` on the child. A long address or code line then cannot widen the column.
- **Wide content.** Code blocks and tables in a post get `overflow-x: auto`. Never put it on the page. Long words and addresses in post text wrap (`overflow-wrap`).
- **Bars.** Toolbar, status bar, taskbar, F-key bar, and softkeys: `align-items: center` and one fixed row height, so every item sits on one center line.
- **Table rows.** Cells align on the text baseline. Below 600 px, each post row is a block: the title on the first line, date, topic, and length on the second.
- **Rows of buttons and fields.** `flex-wrap: wrap`. A field gets `flex: 1 1 <basis>` and `min-width: 0`.
- **Reading columns.** `max-width` and `margin-inline: auto`.
- **Spacing.** `gap` between siblings, not margins.
- **Breakpoints.** 520 px (phones), 600 px (post table, phone mode), 860 px (one column). Do not add others without a reason.
- **Touch.** Phone mode and the MS-DOS F-key bar have tap targets of 44 px or more.
- **Look.** The fixes keep the Win98 bevels, the MS-DOS screen, and the phone LCD.

Test widths: 390 × 844 (phone), 768 × 1024 (tablet), 1280 × 800 (desktop). `e2e/tests/layout.spec.js` opens every view at each width that applies: Win98 (guest and owner views, a post with a long code line, a long address, a wide table, and two videos, one of them playing, the open Start menu, the Topics submenu, the Shut Down dialog, and the end screen), MS-DOS mode (prompt, HELP, DIR, TYPE, a post with videos in text mode), and phone mode at 390 px (standby, menu, lists, a post, Options, Profiles, Snake, a post with videos). For each view it checks:

- `scrollWidth` is not more than the screen width.
- No visible element passes the left or right edge, except inside a box that scrolls or clips sideways.
- The items of each bar have the same center line (1 px tolerance).
- In phone mode, every button and link is 44 × 44 px or more. Links in post text are not in this check.

It saves a full-page screenshot of each view in `e2e/test-results`. CI uploads that folder when a test fails.

## 6. Back end

Status: proposed. Not built.

### 6.1 Jobs

- Store posts, the Now box, passkeys, sessions, counts.
- JSON API for the components. Serve `index.html` and static files.
- Sign in the owner. Check the session on every owner request.
- Never send a non-public post to a guest.
- Fetch and cache surf data.
- Write RSS. Export public posts to git. Build the owner zip.

The server does not build page layout (option A, [decided]).

### 6.2 Stack

| Part | Choice |
|---|---|
| Language | Rust (stable; Charon needs a pinned nightly, proofs only) |
| Web | axum, tokio |
| DB | SQLite, sqlx. WAL mode. |
| Markdown | comrak → syntect (`fancy-regex`) → ammonia |
| Passkeys | webauthn-rs 0.5 (needs OpenSSL at build and run time) |
| Sessions | Own small table, token hashes only (6.6) |
| S3 | aws-sdk-s3 or object_store, virtual-host addressing |
| Backups | Litestream, pinned version |
| HTTP client | reqwest |
| RSS | rss crate |
| TLS | sandcastle's Caddy (6.11) |

Output: one binary, one SQLite file, one static folder. No template library.

### 6.3 Page delivery

1. Request `/posts/{slug}`.
2. The server looks up the slug **through `reveal`** (7.6).
   - Public: serve `index.html` with the title and summary in `<title>`, `og:*`, and `twitter:*` tags, plus the author, canonical, `article:*`, and JSON-LD tags (6.16). Values are HTML-escaped.
     A post with an empty summary gets the first 160 characters of its paragraph text instead, cut at a word. The head, the feed `<description>`, and the post lists all use it.
   - Draft, private, or unknown: serve `index.html` with status **404**, a generic title, and `<meta name="robots" content="noindex">`. No canonical link. No post data.
3. The browser loads the CSS and `components.js`. Their URLs carry a version hash (6.9).
4. For a public post, the HTML already has the full post in the post view (6.16).
5. `<post-view>` calls `GET /api/posts/{slug}` and shows `body_html`.

The same rule (real status, no leak) holds for `/topics/{topic}`: unknown topic → 404.

No JavaScript → a short message. The posts stay readable.

### 6.4 Routes

All routes live in one table in code (`routes.rs`): path, method, access level, handler. The router and the access matrix test (7.4) are both built from this table. axum has no route listing, so this table is the source of truth. The test `every_kind_is_routed` fails if a handler kind has no row in the table.

Pages (return `index.html`):

| Path | Notes |
|---|---|
| `/`, `/about` | The client sends `/about` to `/`. A later PR removes the `/about` route. |
| `/posts/{slug}` | 6.3 |
| `/topics/{topic}` | |
| `/write`, `/write/{id}` | Same page for everyone. Data needs a session. |
| `/setup` | Passkey registration with a setup token in the URL fragment (6.6) |

Public API:

| Route | Result |
|---|---|
| `GET /api/posts` | Public posts, list fields |
| `GET /api/posts/{slug}` | One public post with `body_html`. Else 404. |
| `GET /api/topics` | Topics in order: `slug`, `name` |
| `GET /api/topics/{topic}` | Public posts of a topic |
| `GET /api/site` | Title section, with the intro as HTML |
| `GET /api/now` | Now box |
| `GET /api/surf` | Cached surf data |
| `GET /api/visitors` | Total |
| `GET /api/me` | `{ "owner": bool }`. Never 401. |
| `GET /feed.xml` | RSS |
| `GET /sitemap.xml` | Sitemap of the public pages (6.16) |
| `GET /robots.txt` | Crawler rules and the sitemap address (6.16) |
| `GET /llms.txt` | Guide for AI readers, with a link to each public post (6.16) |
| `GET /media/{key}` | Image (6.8) |
| `GET /healthz` | 200 if the DB and replication are fine |
| `GET /static/*` | CSS, JS, fonts, logo, WASM |

Public responses never change with the session.

Owner API (`/api/owner/*`). No valid session → 401. Every response has `Cache-Control: no-store`. The routes with **A** also accept the agent token (6.6).

| Route | Result |
|---|---|
| `GET /api/owner/posts` **A** | All posts, all states |
| `GET /api/owner/posts/{id}` **A** | One post with `body_md`, `version` |
| `POST /api/owner/posts` **A** | Create a draft |
| `PUT /api/owner/posts/{id}` **A** | Save. Needs `If-Match: <version>`. Mismatch → 409. |
| `POST /api/owner/posts/{id}/state` **A** | Set `state`. Needs `If-Match`. |
| `DELETE /api/owner/posts/{id}` | Delete |
| `PUT /api/owner/now` | Save the Now box |
| `GET /api/owner/site`, `PUT /api/owner/site` | Title section (4.9) |
| `POST /api/owner/topics` | Add a topic |
| `PUT /api/owner/topics` | Rename and order every topic |
| `DELETE /api/owner/topics/{topic}` | Delete a topic without posts |
| `POST /api/owner/uploads` **A** | Upload an image (6.8) |
| `GET /api/owner/export.zip` | All posts, all states, as markdown |
| `GET /api/owner/passkeys` | List passkeys |
| `DELETE /api/owner/passkeys/{id}` | Revoke a passkey. Refused for the last one. |

Auth:

| Route | Result |
|---|---|
| `POST /auth/login/start`, `/auth/login/finish` | Passkey sign-in. Rate limited. |
| `POST /auth/register/start`, `/auth/register/finish` | Add a passkey. Needs a setup token or a session. |
| `POST /auth/logout` | End the session |

### 6.5 Database

Migrations are additive only. Never edit a shipped migration.

```sql
CREATE TABLE posts (
  id           INTEGER PRIMARY KEY,
  slug         TEXT NOT NULL UNIQUE,
  title        TEXT NOT NULL,
  summary      TEXT NOT NULL DEFAULT '',
  topic        TEXT NOT NULL REFERENCES topics (slug),   -- 0002 rebuilt the table without the fixed list
  tags         TEXT NOT NULL DEFAULT '[]',   -- JSON array
  body_md      TEXT NOT NULL,
  body_html    TEXT NOT NULL,
  word_count   INTEGER NOT NULL,
  state        TEXT NOT NULL DEFAULT 'draft' CHECK (state IN ('draft','private','public')),
  version      INTEGER NOT NULL DEFAULT 1,
  published_at TEXT,
  updated_at   TEXT NOT NULL
);

CREATE TABLE topics (slug TEXT PRIMARY KEY, name TEXT NOT NULL, position INTEGER NOT NULL);

CREATE TABLE site (                           -- one row (4.9)
  id INTEGER PRIMARY KEY CHECK (id = 1),
  title TEXT NOT NULL, subtitle TEXT NOT NULL, tagline TEXT NOT NULL,
  intro_md TEXT NOT NULL, updated_at TEXT
);

CREATE TABLE now_box (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  body_md TEXT NOT NULL, body_html TEXT NOT NULL, updated_at TEXT NOT NULL
);

CREATE TABLE passkeys (
  id BLOB PRIMARY KEY, passkey TEXT NOT NULL, label TEXT NOT NULL,
  created_at TEXT NOT NULL, last_used_at TEXT
);

CREATE TABLE sessions (
  token_hash BLOB PRIMARY KEY,                -- SHA-256 of the cookie value
  created_at TEXT NOT NULL, expires_at TEXT NOT NULL
);

CREATE TABLE setup_tokens (
  token_hash BLOB PRIMARY KEY,
  expires_at TEXT NOT NULL, used_at TEXT
);

CREATE TABLE agent_token (
  id INTEGER PRIMARY KEY CHECK (id = 1),      -- at most one
  token_hash BLOB NOT NULL, created_at TEXT NOT NULL
);

CREATE TABLE visits (day TEXT PRIMARY KEY, count INTEGER NOT NULL);

CREATE TABLE heartbeat (id INTEGER PRIMARY KEY CHECK (id = 1), at TEXT NOT NULL);
```

- SQLite settings: `journal_mode=WAL`, `busy_timeout=5000`. Litestream runs checkpoints. The app does not.
- The DB lives on a named Docker volume.
- `heartbeat` gets a write every 10 min, so the replica age always means something (6.12).
- No secret is stored in plain form. A leaked backup gives no way to sign in.

### 6.6 Sign-in

- One owner. No sign-up.
- **Setup token** (first passkey, or a lost passkey):
  - Only from the CLI: `docker compose exec logbook-app logbook setup-link`.
  - Prints `<origin>/setup#<token>` once, to stdout. Never written to logs.
  - The token is in the URL fragment, so the browser never sends it in a request line, a server log, or a `Referer` header. The page posts it in a JSON body.
  - Valid 15 min. Single use. Marked used in the same transaction that adds the passkey.
  - Only the hash is stored.
- More passkeys: from a session, in the editor.
- Revoke: `DELETE /api/owner/passkeys/{id}`. The last passkey cannot be revoked. Use the CLI for a full reset.
- RP ID = the host of `LOGBOOK_ORIGIN`. Subdomains are allowed, so passkeys also work on `drill.<DOMAIN>` (6.12).
- The RP ID cannot be an IP address. Local development uses `http://localhost:8080`.
- **Agent token** (for `unclebill`, 6.17):
  - Only from the CLI: `logbook agent-token`. Prints it once, to stdout. A new token replaces the old one. `logbook agent-token revoke` deletes it.
  - Random 32 bytes, sent as `Authorization: Bearer`. The DB stores only its SHA-256. No expiry.
  - It opens only `Agent` routes: list, read, create, save, and set the state of posts, and upload images. It cannot delete a post, export, or change passkeys, topics, the Now box, or site settings.
  - The CSRF check stays on: the client sends the site `Origin`.
- Session cookie: random 32 bytes. `HttpOnly`, `Secure`, `SameSite=Strict`, `Path=/`, 30 days. The DB stores only its SHA-256.
- CSRF, for every write:
  - `SameSite=Strict` cookie.
  - `Origin` header must equal `https://<DOMAIN>`.
  - `Content-Type: application/json` (uploads: `multipart/form-data` plus the `Origin` check).
  - No token needed.
- The blog domain must not be a subdomain of a sandcastle domain, so sandcastle is never "same-site".
- Rate limit on `/auth/*`: 20 requests per minute per client IP (`LOGBOOK_AUTH_RATE_LIMIT`). The client IP is the rightmost `X-Forwarded-For` entry that is not a trusted proxy. The app trusts that header only when the direct peer is in `LOGBOOK_TRUSTED_PROXIES` (the `edge` network).
- Passkey ceremonies (start → finish) live in memory for 5 minutes and work once.
- Route access levels in `routes.rs`: `Public` (never depends on the session), `Session` (`/api/me`: depends on the session, `no-store`, never 401), `Auth` (`/auth/*`: rate limited, `no-store`), `Owner` (401 without a session, `no-store`), `Agent` (401 without a session or the agent token, `no-store`).

### 6.7 Markdown pipeline

`render(md) -> html`, one function, used by the server at save time and by the WASM preview:

1. comrak: CommonMark + GitHub tables, footnotes, task lists. Raw HTML is escaped and shows as text (comrak's default drops it silently).
2. syntect: code highlighting with classes, not inline styles (CSP).
   - Line numbers with the HackMD fence syntax: ```` ```rust= ```` numbers from 1, ```` ```rust=10 ```` from 10. No `=`, no numbers. Each number is a `<span class="hl-ln">` that copying skips (`user-select: none`).
   - `bend` and `bend2` use the Python grammar (no Bend grammar exists). An unknown language stays plain text, with numbers if asked.
3. ammonia: allow-list of tags and attributes. Links get `rel="noopener noreferrer"`. Only `http`, `https`, `mailto`, and relative URLs.

Video blocks (4.10): before the HTML step, a ```` ```video ```` block with a valid YouTube address becomes a `<video-embed>` element (a comrak raw node). The allow-list accepts `video-embed` with checked attributes only. Any other video block goes through step 2 as code.

### 6.8 Uploads

- Max 10 MB.
- Allowed: PNG, JPEG, WebP, GIF. Checked by magic bytes, not by name or header.
- **No SVG.** Same-origin SVG is stored XSS.
- The server decodes and re-encodes each image. This removes EXIF (GPS) and other metadata. Limits: 8000 × 8000 pixels, 256 MB for decoding. An animated GIF keeps only its first frame.
- Key = `<sha256 hex>.<ext>`, made by the server. Stored in the bucket under `uploads/`.
- `/media/{key}`: key checked by `media_key_ok` (7.6). Fixed `Content-Type` from the extension. `X-Content-Type-Options: nosniff`. Long cache.
- Local disk cache (bucket only): max 1 GB; above that, the oldest files go until it is under 90 %.
- Without `S3_BUCKET`, images go to a local folder (`LOGBOOK_MEDIA_DIR`), for development and tests.
- The editor inserts `![](/media/<key>)` from the IMG button or a pasted image. The exports carry the images: the zip has all of them, the git export only the ones that public posts use.

### 6.9 HTTP headers

Set by the app on every response:

```
Content-Security-Policy: default-src 'self'; script-src 'self' 'wasm-unsafe-eval';
  style-src 'self'; img-src 'self' data:; font-src 'self'; connect-src 'self';
  frame-src https://www.youtube-nocookie.com;
  object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'
Strict-Transport-Security: max-age=63072000; includeSubDomains
X-Content-Type-Options: nosniff
Referrer-Policy: strict-origin-when-cross-origin
Permissions-Policy: camera=(), microphone=(), geolocation=()
```

`Cache-Control`:

- Pages, the public API, and unversioned static files: `no-cache`. The browser revalidates with `ETag` or `Last-Modified`.
- `/static/*` with the current version hash in `v`: `public, max-age=31536000, immutable`.
- `/media/*`: `public, max-age=31536000, immutable`. The key is a content hash (6.8).
- `/feed.xml`, `/sitemap.xml`, `/robots.txt`, `/llms.txt`, and `/api/surf`: `public, max-age=300`.
- Owner API, `/api/me`, and `/auth/*`: `no-store` (6.4, 6.6).

Static file versions [decided]:

- At startup the server hashes each file in `static/`. The version is the first 10 hex characters of the SHA-256 of the file. Each file has its own hash, so a change to one file keeps the cache of the others.
- The server adds `?v=<hash>` to each double-quoted `"/static/..."` URL in `index.html` (`href`, `src`, and `<meta content>`). A new static file needs no code change.
- The server adds `?v=<hash>` to each `url(...)` in the CSS files and sends the CSS from memory. The hash of a CSS file is the hash of this new text, so a new font also changes the CSS URL.
- `components.js` reads the WASM URL from `<meta name="asset-wasm">`. Without it, the script uses the plain path.
- A missing or wrong `v` gets the current file with `no-cache`, not a 404. Old pages and direct links still work.
- The image is immutable, so the hashes do not go stale. If a file changes after startup, its hash no longer matches, and the file gets `no-cache`.

### 6.10 Export [decided; git export off in production]

- Each public post → `posts/<slug>.md` with a front-matter header: `title`, `slug`, `summary`, `topic`, `tags`, `state`, `published`, `updated`. Values are JSON strings, so any title round-trips, and other YAML readers parse them too. The Now box → `now.md`. Images → `images/` (step 6b).
- Target: a **separate public repo**, `logbook-posts`. Not the code repo. Reason: a deploy key can push any branch of its repo. On the code repo, a pushed workflow file could read the CI secrets, which include the root key of the shared VPS.
- The server pushes with a deploy key for `logbook-posts` only.
- Runs 10 s after each owner change (save, state, delete, Now box), and once a day. It commits only when a file changed. It needs `git` and `openssh-client` in the image.
- Only `public` posts. A post that leaves `public` disappears from the next export. Its old versions stay in git history.
- One-way. Edits in `logbook-posts` do not come back.
- Production does not use the git export (decided 2026-10-04). Public posts are in the same bucket backup as all other posts (6.12), so a second copy is not necessary. The code stays. It is off without `EXPORT_REPO`.
- Owner zip (`/api/owner/export.zip`): all posts, all states. Downloaded by the browser.

All posts exist only in the DB, its backup in the private bucket, and owner zips.

### 6.11 Hosting

Same Hetzner VPS as sandcastle. Same deploy patterns (`sandcastle/deploy/README.md`).

| | sandcastle | blog |
|---|---|---|
| Compose project | `/srv/sandcastle` | `/srv/logbook` |
| Data | Postgres | SQLite + Litestream |
| Repo | own | own, public |
| CI | own | own |

**Shared Caddy.** Sandcastle's Caddy owns ports 80 and 443.

- Docker network `edge` connects sandcastle's Caddy and the blog app.
- Docker network `edge` has the fixed subnet `172.30.0.0/24`. The app trusts `X-Forwarded-For` from that subnet only.
- Sandcastle's Caddyfile ends with `import /etc/caddy-sites/*.caddy`. Host folder `/srv/edge/sites/` is mounted at `/etc/caddy-sites/`. (Sandcastle mounts `/etc/caddy` read-only, so the folder cannot go inside it.) An empty folder is valid.
- The blog owns its file, `deploy/logbook.caddy`. The deploy replaces `__DOMAIN__` with `DOMAIN` from `.env`:

  ```
  __DOMAIN__ {
  	encode zstd gzip
  	reverse_proxy logbook-app:8080
  }
  ```

- Blog deploy, Caddy step:
  1. Fail with a clear message if sandcastle's Caddy is not running or not on `edge`. (So sandcastle deploys first on a new server.)
  2. Keep the old file as `.bak`. Write the new file. Run `caddy validate` on the full config inside the Caddy container.
  3. If valid: run `caddy reload`.
  4. If not valid: put the old file back and stop. Caddy did not reload, so the live config does not change.
  5. `curl https://<DOMAIN>/healthz` until it answers (2 min; the first deploy waits for the certificate).

  [verified 2026-10-04] Local test with `caddy:2`: import of the folder, validate, reload, and the rollback of a bad file.

One-time edits to sandcastle:

1. `compose.yaml`: add the external `edge` network to `caddy` (keep the default network). Mount `/srv/edge/sites:/etc/caddy-sites:ro`.
2. `Caddyfile`: add `import /etc/caddy-sites/*.caddy`.
3. Deploy script, before `docker compose up`: `docker network inspect edge >/dev/null 2>&1 || docker network create --subnet 172.30.0.0/24 edge` and `mkdir -p /srv/edge/sites`.

**Blog container:**

- `deploy/compose.yaml`: service `app`, alias `logbook-app` on `edge`. No host port.
- Memory limit 512 MB. Docker log rotation (10 MB × 3).
- Litestream inside the image. Start sequence: 6.12.

**Bucket:** `logbook`, private, in its **own Hetzner project** (not the sandcastle project). [verified 2026-10-04] Hetzner docs: "each key pair is automatically valid for every Bucket within the same project." Bucket policies can restrict keys, but a separate project is simpler.

| Prefix | Content | Writer |
|---|---|---|
| `db/` | SQLite replica | Litestream |
| `uploads/` | Images | App |

The server disk holds only rebuildable things: image, local DB copy, image cache.

**Hetzner S3 notes** (from sandcastle `tools/atlas/packs-sync.py`):

- Endpoint: `https://<location>.your-objectstorage.com`.
- Virtual-host addressing. Hetzner denies path-style writes. Litestream: `force-path-style: false`, set explicitly.
- Litestream: `sign-payload: true`, set explicitly. Test one real write to the bucket before the first deploy.
- Signed payloads. Hetzner denies unsigned uploads above about 20 MB.
- Region: `auto`.
- aws-sdk-rust: set request checksum calculation and response checksum validation to `WhenRequired`. The newer default (`WhenSupported`) breaks many S3-compatible stores. [build-check] One test upload to Hetzner.

**Secrets.** Same split as sandcastle. GitHub secrets hold the env file text. CI writes them with mode 600. All deploy secrets live in a GitHub **Environment** `production` that only `master` can use.

`STACK_ENV`:

```
IMAGE=ghcr.io/eserilev/blog
DOMAIN=unclebill.blog
```

`PROD_ENV`:

```
LOGBOOK_ORIGIN=https://unclebill.blog   # the passkey RP ID; never change it
S3_ENDPOINT=https://<location>.your-objectstorage.com
S3_BUCKET=logbook
S3_ACCESS_KEY=...
S3_SECRET_KEY=...
NWS_USER_AGENT=logbook (<contact email>)
S3_FORCE_PATH_STYLE=false   # Hetzner: virtual-host style; the bucket goes into the endpoint host
HEALTHCHECK_URL=...
# RESTORE_ONLY=1             # drills only (6.12)
```

`ALLOW_EMPTY_START` is a Deploy input, not a secret, so it cannot stay on by mistake. Examples: `deploy/.env.example`, `deploy/prod.env.example`.

Reused from sandcastle: `VPS_HOST`, `VPS_USER`, `VPS_SSH_KEY`, `VPS_FINGERPRINT`.

Keep `PROD_ENV` in a password manager. `PROD_ENV` + the bucket = the whole blog.

Public-repo CI rules: never use `pull_request_target`. Workflows from forks get no secrets.

### 6.12 Backups and recovery

**Container start:**

1. `litestream restore -if-db-not-exists -if-replica-exists`.
2. If there is still no DB:
   - `ALLOW_EMPTY_START=1` → create a new DB. (First deploy only. Remove the line after.)
   - Else → exit with "no replica found in <bucket>/db; refusing to start empty". A wrong bucket name never starts an empty site.
3. If `RESTORE_ONLY=1` → run the app with no replication. Local writes are thrown away. (Drills.)
4. Else → `litestream replicate -exec logbook`. Litestream exits when the app exits. Docker restarts the container.

[verified 2026-10-04] Litestream v0.5 docs: `restore -if-db-not-exists`, `restore -if-replica-exists`, `restore -timestamp`, and `replicate -exec` exist with this behavior. Pin one v0.5.x version in the Dockerfile.

**Litestream config** (`deploy/litestream.yml`, checked against v0.5.17): a `replica:` block per database with `type: s3`, `bucket`, `path: db`, `endpoint`, `region`, `force-path-style`, `sign-payload: true`. Top level: `snapshot.interval: 24h`, `snapshot.retention: 720h` (30 days; the default is 24h).

Point-in-time restore (`-timestamp`): exact only inside `l0-retention` (default 5 min). Older restore points land on compaction levels (hourly at L3) and daily snapshots, back 30 days.

**Bucket safety** [verified 2026-10-04]: Hetzner supports versioning and object lock. Lifecycle rules support noncurrent-version expiry (`NoncurrentDays`) only.

- Turn on versioning and object lock (governance mode, 35 days) on `logbook`. The app key can delete `db/`, but a deleted object stays as an old version. A compromised server cannot destroy the backups.
- Lifecycle rule: expire noncurrent versions after 40 days. Litestream deletes old files every day, so without this rule, storage grows forever.
- Object lock must be chosen when the bucket is created.

**Recovery** (the VPS is dead; both apps are down):

1. New VPS, as in sandcastle "One-time: the VPS".
2. Move the Primary IP to it, or update DNS A records. [verified 2026-10-04] Hetzner: a Primary IP moves only to a server in the same location, the target server must be powered off, and the IP must first be removed from the old server. So create the new VPS in the same location, power it off, move the IP, power it on.
3. Update `VPS_HOST` and `VPS_FINGERPRINT` in both repos.
4. Restore and deploy sandcastle (its runbook).
5. Run the blog workflow **Deploy** (`workflow_dispatch`, input: commit SHA, or empty for the head of `master`). It builds the image from that commit (cached) and runs no tests. It works at any time.
6. Open the site. Sign in with a passkey. Lost passkey → CLI setup link (6.6).

The blog needs no file from the old server.

If the old VPS is only unreachable and still running, power it off first. Two writers on one replica damage the backup.

**First deploy:** run Deploy by hand with `allow_empty_start` on. Then `docker compose -f /srv/logbook/compose.yaml exec app logbook setup-link` and register a passkey. Later deploys leave the flag off.

**Rollback:** run Deploy by hand with the old commit SHA. It tags that image `prod`. After a migration, an old image refuses the newer schema (sqlx). Then rollback needs a point-in-time restore to before the migration. Write this in the PR of every migration.

**Checks:**

- **Replica age** (only with a bucket): every 10 min, the first time 1 min after start, the app reads the age of the newest object under `db/`. Older than 1 h, or no replica, or an unreadable bucket → `/healthz` fails with 503.
- **Nightly backup check** (`checks.rs`, only with a bucket): every 24 h, the first time 1 h after start. `litestream restore -o <temp>`, then `PRAGMA integrity_check`, then the restored `heartbeat` must be less than 1 h old. Then ping `HEALTHCHECK_URL` (success) or `HEALTHCHECK_URL/fail`. A missed ping → email (healthchecks.io). The same check by hand: `logbook check-backup`.
- **Uptime:** an external monitor calls `/healthz`.
- **Drill, twice a year:** a test VPS with `RESTORE_ONLY=1`, at `drill.<DOMAIN>`. Check posts, images, and passkey sign-in (RP ID is the parent domain). `RESTORE_ONLY` means the drill never writes to the production replica.

### 6.13 Deploys

Workflow **CI** (push to `master`, PRs): all gates of 7.9.

Workflow **Deploy** (`.github/workflows/deploy.yml`):

- On each push to `master` (a merged PR): automatic, at once. It does not wait for CI on `master`, because the PR passed CI before the merge. Never for a PR or a fork. Only when the repo variable `DEPLOY_ENABLED` is `true`.
- By hand (`workflow_dispatch`, inputs: SHA, `allow_empty_start`): first deploy, recovery, and rollback.
- Steps: build `ghcr.io/eserilev/blog:sha-<commit>` → tag it `prod` → copy `compose.yaml` and `logbook.caddy` to `/srv/logbook` → write `.env`, `prod.env` (mode 600) → make sure that `edge` exists with its subnet and that sandcastle's Caddy is on it → `docker compose pull && docker compose up -d` → Caddy step and health check (6.11).
- One deploy at a time. A deploy in progress is never cancelled.
- Runs in the `production` Environment. Actions pinned to commits. Runbook: `deploy/README.md`.

### 6.14 Layout

```
blog/
├── Cargo.toml                 workspace
├── crates/
│   ├── logbook-core/          pure logic. No I/O, no async, no unsafe. Verified (7.6).
│   │   └── src/ policy.rs slug.rs media.rs post.rs
│   ├── logbook-paint/         Paint pixel logic (11.9). Integers only. Verified (7.6).
│   ├── logbook-render/        render(): comrak + syntect + ammonia. Server and WASM.
│   ├── logbook-server/
│   │   ├── migrations/
│   │   └── src/ main.rs routes.rs config.rs db.rs auth.rs pages.rs posts.rs
│   │            now.rs surf.rs media.rs uploads.rs headers.rs checks.rs
│   │            feed.rs export.rs counter.rs cli.rs assets.rs seo.rs
│   └── unclebill/             CLI that publishes markdown drafts (6.17)
├── editor-wasm/               logbook-render for the browser; build.sh → static/wasm/
├── paint-wasm/                logbook-paint + undo for the browser; build.sh → static/wasm/
├── static/                    index.html, CSS, JS components, fonts, logo
├── fuzz/                      cargo-fuzz targets, seed inputs in fuzz/seeds/
├── proofs/                    Lean 4: Aeneas output + proofs
├── e2e/                       Playwright
├── deploy/                    Dockerfile, entrypoint.sh, restore-test.sh, compose.yaml, compose.test.yaml,
│                              logbook.caddy, litestream.yml, *.env.example, README.md
├── .github/workflows/         ci.yml, deploy.yml, nightly.yml
└── designs/                   mockups
```

### 6.15 Build order

Each step ends working, with its tests.

1. **Scaffold.** Workspace, three crates, axum serving the split mockup (no inline scripts, self-hosted fonts, CSP). CI: fmt, clippy, deny, tests.
2. **Posts.** SQLite, `posts`, `render()`, `logbook-core` (`reveal`, slugs), public API, `<head>` tags, path router. Litestream start sequence with a local S3 (SeaweedFS). First fuzz targets. Restore test.
3. **Sign-in.** Passkeys, sessions, CSRF checks, CLI setup link, revoke. Route table + access matrix. Playwright passkey test.
4. **Proofs.** One-day Aeneas spike on `make_slug` and `filter_public` first. If the spike fails, cut the scope (7.6). Then the theorems and the CI job. (Done: T1–T12.)
5. **Editor.** Owner API, versions and 409, `<md-editor>`, WASM preview.
6. **Extras.** In two PRs. 6a: Now box, RSS, counter, export, route-kind test. 6b: uploads, surf report.
7. **Deploy.** Dockerfile, compose, Caddy step, workflows, sandcastle edits, Hetzner project and bucket, domain.
8. **Drill.** Full drill (6.12).

### 6.16 Search engines and AI readers [built]

Goal: a search for "Eitan Seri-Levi" finds the site, and each post ranks for its topic. Only real data goes in (section 8): the name, the handle, the two profiles, the site values (4.9), and the public posts and topics. No `<meta name="keywords">`. No keyword lists. No hidden text other than the post links below.

**The name.** `AUTHOR_NAME` in `head.rs` is "Eitan Seri-Levi". The server fills it into the `<!--site:author-->` marker, and `<!--site:year-->` gets the current UTC year. The scripts read the name from the footer (`#site-author`). The name shows:

- In the Win98 footer: "© <year> Eitan Seri-Levi".
- In the Win98 post byline, the MS-DOS `TYPE` byline, and the phone post meta line: "by Eitan Seri-Levi".

**Head tags** (`head_tags`, every page, all values escaped):

- `<meta name="author">`, `twitter:card` = `summary`, `twitter:site` and `twitter:creator` = `@0xUncleBill`, and the `og:*` tags (6.3).
- `<link rel="canonical">` with the absolute URL. Not on a 404 page, which has `noindex`. `/about`, `/write`, and `/setup` use the home URL.
- Posts: `article:published_time` (`published_at`), `article:modified_time` (`updated_at`), `article:author`.
- Titles do not change: the home page has the site title, a post has "Post title · Site title".

**JSON-LD.** One `<script type="application/ld+json">` in the head block, built with `serde_json`. It is data, so the CSP does not block it, and it is the only inline script. `<`, `>`, and `&` in the JSON become `\u003c`, `\u003e`, and `\u0026`, so no value can close the element. One `@graph`:

| Node | Pages | Values |
|---|---|---|
| `Person`, `@id` `<origin>/#person` | All | `name`, `alternateName` ["Uncle Bill", "@0xUncleBill"], `url` (the home page), `sameAs` (GitHub, X) |
| `WebSite`, `@id` `<origin>/#website` | All | `name` (site title), `url`, `inLanguage` "en", `author` → Person |
| `BlogPosting` | Public post | `headline`, `description` (summary), `datePublished`, `dateModified`, `url`, `mainEntityOfPage`, `author` → Person, `isPartOf` → WebSite, `keywords` (topic name, then tags), `inLanguage` "en" |
| `CollectionPage` | Topic | `name` (topic name), `url`, `isPartOf` → WebSite |

**Sitemap.** `GET /sitemap.xml`, `application/xml`. The home page, each public post (`lastmod` = the date of `updated_at`), and each topic with a public post, in sidebar order. Built through `filter_public`, so a draft or private post never appears.

**Robots.** `GET /robots.txt`, plain text:

```
User-agent: *
Allow: /
Disallow: /write
Disallow: /setup
Disallow: /api/owner/

Sitemap: <origin>/sitemap.xml
```

**Post links in the HTML.** The server writes the public posts into two markers, so a crawler finds them without the scripts:

- `<!--site:post-rows-->`: the rows of the Win98 post table (on a topic page, only that topic). `<post-list>` replaces them when it loads.
- `<!--site:post-links-->`: a `<nav aria-label="Posts">` list of links on the phone standby screen. Google crawls as a phone, and phone mode hides the Win98 page (`display: none`). So this list stays in the page in phone mode. It is visually hidden (`.sr-only`), not `display: none`: screen readers and crawlers get the same real links. When the keyboard focus moves into it, it shows as a box. Each link is a 44 px touch target.

**Post text in the HTML.** Most AI crawlers do not run scripts. So on `/posts/{slug}` the server writes the topic link, the title, the byline, and the sanitized `body_html` into the post view (`<!--site:post-topic-->`, `post-title`, `post-byline`, `post-body`). It also hides the home view and shows the post view, because text extractors skip `hidden` elements. The values come from a `FullPost`, which only a `PublicPost` can make. A 404 page has no post data. `<post-view>` writes the same values when it loads.

**AI guide.** `GET /llms.txt`, plain text in the llmstxt.org format: the site title, the tagline, each public post (link, topic, date, summary), the feed, and the sitemap. Built through `filter_public`. The markdown source of a post is not public: guests get HTML only.

**Tests.** `tests/seo.rs`: head tags, JSON-LD values, script escape, no canonical on 404, the post lists, the sitemap with hidden posts, robots.txt, the post text in the HTML, llms.txt, `dc:creator`. The access matrix covers the routes. `e2e/tests/seo.spec.js`: the name in Win98, MS-DOS, and phone mode, the post table and a post without scripts, and the phone links in an iPhone 13 context.

**Search Console (owner, one time).** Add the property `https://unclebill.blog`, verify it, submit `/sitemap.xml`, and request indexing of the home page and the posts.

### 6.17 Publishing from a file: `unclebill` [built]

`crates/unclebill` sends a markdown file to the blog with the agent token (6.6). An AI agent runs it for the owner. `unclebill --help` lists the commands: `check`, `draft`, `publish`, `unpublish`, `link`, `topics`, `login`. Answers are JSON.

- The title is the first `# ` heading. It leaves the body, because the page shows the title. Topic, tags, and summary are options. An update keeps the old values.
- Local images must be in the folder of the file. They are uploaded, and the addresses change in the post. The file never changes.
- These stop a save: no title, no text, a `TODO(you)`, a missing image, a link to a local file, an unknown topic, a slug that another post has.
- `~/.local/state/unclebill/links.json` (or `UNCLEBILL_LINKS`) says which file is which post, with a hash of the last save. If the title or body on the blog has another hash, the post was changed there: a save stops and shows the diff. `--overwrite` replaces the change.
- `draft` refuses a public post, because a save changes it for readers.
- The token is in the macOS Keychain (`unclebill`, `agent`), or in `~/.config/unclebill/token` with mode 600. It goes only to `https://unclebill.blog`. A test server needs `UNCLEBILL_ORIGIN` and `UNCLEBILL_TOKEN`.
- Tests: `crates/unclebill/tests/publish.rs` runs it against the real server.

## 7. Testing and verification

| Layer | Tool | Catches |
|---|---|---|
| Unit | nextest | Wrong logic |
| Property | proptest | Unexpected edge cases |
| Fuzz | cargo-fuzz | Crashes, unsafe output on hostile input |
| Integration | in-process axum + SQLite | Wrong API behavior |
| Access matrix | test built from the route table | Leaks, missing session checks |
| Browser | Playwright | Broken components and sign-in |
| Restore | Compose + SeaweedFS (local S3) | A backup that cannot come back |
| Mutation | cargo-mutants | Tests that check nothing |
| Proofs | Charon + Aeneas + Lean 4 | Any input that breaks the `logbook-core` functions. Only those functions. |

### 7.1 Rules

- `#![forbid(unsafe_code)]` in every crate, except the `abi` module of `editor-wasm`: the WASM memory shim (three functions, each with a `SAFETY` comment). The rest of that crate denies unsafe code.
- `cargo fmt --check`, `cargo clippy -- -D warnings` with `clippy::pedantic`.
- `cargo deny`: licenses, duplicates, advisories.
- Each bug fix adds a test that fails without it.
- Coverage (`cargo llvm-cov`) reported, not a gate.

### 7.2 Property tests

- **Sanitizer:** for any markdown, the output has no `<script>`, `<iframe>`, `<object>`, `<style>`, `<svg>`, `<video>`, no `on*` attribute, no `javascript:` or `data:` URL. A `data-id` of a `<video-embed>` is always an 11-byte ID (T18). Checked by parsing with html5ever and walking every node.
- **Preview = server:** for any markdown, WASM `render()` and native `render()` give the same bytes.
- **Export round trip:** `parse(write(post)) == post`.
- **Head tags:** for any title and summary, the output `<head>` parses with exactly the expected elements.
- **Server = core:** for any post set, the public API returns exactly `filter_public` of it.
- **Paint core** (`logbook-paint`): the same rules as P1–P10 (7.6) on small random canvases. Flood fill equals a breadth-first reference fill. Lines start and end at their points, have no gaps, and stay in their box. Flips, invert, and four rotations give the first canvas. The color eraser and the outline change only the pixels they own. Copy then paste at the same place, neutral stretch, and zero skew change nothing. No function panics on any canvas, also one whose fields do not agree.
- **Paint undo** (`paint-wasm`): any 0–30 actions, then the same number of undos, give the first picture. Undo all then repeat all gives the last picture. Both canvases stay valid after every action. The history keeps at most 30 steps and at most 128 MiB (`UNDO_BYTES`): a 4096 × 4096 picture keeps 2 steps. WASM memory never shrinks, so this cap sets the most memory that undo can take.

### 7.3 Fuzz targets

| Target | Input | Oracle |
|---|---|---|
| `render` | markdown bytes | No panic. Passes the sanitizer check, video IDs included. |
| `frontmatter` | export file bytes | No panic. Parses → round trip holds. |
| `post_input` | JSON body of `PUT /api/owner/posts/{id}` | No panic. Accepted input always meets the limits (title, summary, tags, body). |
| `slug` | title bytes + id | Passes the slug rules (4.3). |
| `media_key` | path bytes | No panic. Agrees with T10. |
| `video_source` | first line of a video block | No panic. `youtube_id` agrees with the rule of T18. An ID from the renderer is 11 ID bytes. |
| `head_tags` | title + summary + site title, plus a private post | Output never breaks out of an attribute. Never contains the private title. The JSON-LD parses and keeps the title. |
| `image` | image bytes | No panic in decode and re-encode. Output has no EXIF. |
| `paint_ops` | a sequence of up to 30 Paint actions on a small picture | No panic. Both canvases stay valid after each action. The same number of undos gives the first picture. |
| `paint_canvas` | any canvas (also one whose fields do not agree) and any numbers | No pixel function panics (P10). An invalid canvas does not change. A clipped rectangle is inside the canvas (P9). |

Seed inputs live in `fuzz/seeds/<target>/`. The generated corpus is not committed. Each crash → a regression test. PR: 60 s per target. Nightly: 30 min per target, as a CI matrix.

### 7.4 Integration and access matrix

Access matrix (one test):

- Built from `routes.rs`, so every route is covered. A route with no expected result fails the test.
- Viewers: guest, owner, guest with a revoked session, guest with an expired session, the agent token, a replaced agent token.
- Data: posts in all three states, with unique marker strings in each title and body.
- Checks per route: status code. No marker of a non-public post anywhere in a non-owner response (body and headers), page routes included. `Cache-Control: no-store` on every non-public route. Public routes give the same response to every viewer.
- The owner gets a fresh session for every request, because `/auth/logout` ends a session.

Other integration tests:

- Owner writes without a session → 401. Wrong `Origin` or wrong content type → 403.
- `If-Match` mismatch → 409.
- Rate limit on `/auth/*`, with the client IP from trusted `X-Forwarded-For` only.
- RSS and export: public posts only.
- Setup token: expires after 15 min, works once, never appears in logs.
- Last passkey cannot be revoked.
- Uploads: SVG refused, wrong magic bytes refused, EXIF removed, size limit.
- `/posts/{private}` and `/posts/{unknown}`: status 404, `noindex`, no marker.
- Security headers present on every route.
- The CSP has `frame-src https://www.youtube-nocookie.com` and no other third-party origin.
- Start with an empty bucket and no `ALLOW_EMPTY_START` → refuses to start.

### 7.5 Browser tests

Playwright, Chromium:

- Guest view: no owner controls.
- Passkey sign-in with the Chromium virtual authenticator: setup link → register → sign out → sign in.
- Editor: preview updates. Publish public, private, draft. Sign out → private and draft are gone.
- Two tabs edit one post → the second save shows the conflict message.
- Now box edit.
- No CSP violations in the console on any page.
- Keyboard: every control reachable, focus visible.
- Screenshot comparison: home, post, editor.
- MS-DOS mode (`dos.spec.js`): toggle and reload, DIR then TYPE, a deep link, Back, WIN, F-keys, keyboard only, 390 px layout.
- Phone mode (`phone.spec.js`): see 11.8.
- Start menu (`start.spec.js`): see 11.3.
- Win98 apps (`windows.spec.js`, `desktop.spec.js`, `notepad.spec.js`, `paint.spec.js`): see 11.9.
- Video embeds (`video.spec.js`): a stub page stands in for the YouTube player and answers its `postMessage` protocol, so CI never loads YouTube. The tests: no request to another host before the click, one click that loads and plays, the frame address and attributes, the Win98 buttons, seek bar, volume, and status, a message from another origin that changes nothing, Pause, Stop, and a mode change before a late answer, the 10 s handshake limit, the end of the video, one video at a time with two embeds, a volume change before the answer, MS-DOS text mode and its keys, the phone LCD tint and keys, a mode change that pauses a hidden video, and the editor preview.

### 7.6 Formal verification (Aeneas)

Charon reads the Rust code. Aeneas translates it into a pure Lean 4 model. Each function returns `ok v`, or `fail` (panic, overflow, out of bounds). Theorems about the model are theorems about the Rust code.

Scope: `logbook-core` and `logbook-paint`. Their rules: no I/O, no async, no `dyn`, no `String` (bytes only), plain structs, enums, loops, `Option`, `Result`, `Vec`.

**Verified API:**

```rust
pub enum State { Draft, Private, Public }

pub struct Post {
    pub id: u64, pub state: State, pub topic: Topic, pub word_count: u32,
    pub slug: Vec<u8>, pub title: Vec<u8>, pub summary: Vec<u8>, pub tags: Vec<u8>,
    pub body_html: Vec<u8>, pub published_at: Option<Vec<u8>>, pub updated_at: Vec<u8>,
}

/// Safe for a guest. Private field. Only `reveal` builds it.
/// No Default, Deserialize, Clone-from-Post, or From<Post>.
pub struct PublicPost(Post);

pub fn reveal(p: Post) -> Option<PublicPost>;
pub fn filter_public(ps: &[Post]) -> Vec<PublicPost>;
pub fn make_slug(title: &[u8], id: u64) -> Vec<u8>;
pub fn media_key_ok(key: &[u8]) -> bool;
pub fn youtube_id(url: &[u8]) -> Option<usize>;
pub fn reading_minutes(words: u32) -> u32;

// Security decisions (T13–T17). The server reads the request and the database,
// then calls these functions for the decision.
pub fn write_allowed(is_read: bool, origin_matches: bool, has_body: bool,
                     content_type: &[u8], is_upload_path: bool) -> bool;
pub fn is_json(content_type: &[u8]) -> bool;
pub fn is_multipart_form(content_type: &[u8]) -> bool;
pub fn escape_html(s: &[u8]) -> Vec<u8>;
pub enum ClientAddr { Peer, Hop(usize) }
pub fn client_addr(peer_trusted: bool, hop_trusted: &[bool]) -> ClientAddr;
pub enum Access { Public, Session, Auth, Owner }
pub enum SessionState { NoCookie, Unknown, Expired, Valid }
pub enum Decision { Allow, Unauthorized }
pub fn authorize(level: Access, state: SessionState) -> Decision;
pub fn session_valid(now: i64, expires_at: i64) -> bool;
pub fn setup_token_usable(now: i64, expires_at: i64, used: bool) -> bool;
pub fn setup_token_expiry(now: i64) -> i64;
```

Guest code paths use `PublicPost` only. Owner paths use `Post`. A guest route that tries to send a `Post` does not compile.

**Theorems** (Lean names in `proofs/Logbook/`):

| # | Name | Statement | Meaning |
|---|---|---|---|
| T1 | `reveal_spec` | `reveal p = ok r → (r.isSome ↔ p.state = Public)` | Exactly the public posts pass. |
| T2 | `reveal_id` | `reveal p = ok (some q) → q.inner = p` | `reveal` does not change the post. |
| T3 | `filter_public_spec` | `filter_public ps = ok qs → qs.map inner = ps.filter (·.state = Public)` | The guest list is exactly the public posts, in order. |
| T4 | `slug_charset` | `make_slug t i = ok s → ∀ c ∈ s, c ∈ [a-z0-9-]` | No `.`, `/`, `\` ever. |
| T5 | `slug_shape` | `make_slug t i = ok s → 1 ≤ s.len ≤ 80 ∧ s[0] ≠ '-' ∧ s[s.len-1] ≠ '-' ∧ "--" ∉ s` | Never empty, short, clean. |
| T6 | `slug_plain` | `t ∈ [a-z0-9]⁺ ∧ t.len ≤ 80 → make_slug t i = ok t` | A plain title is its own slug. Rules out a function that ignores its input. |
| T7 | `slug_fallback` | `(∀ c ∈ t, c ∉ [A-Za-z0-9]) → make_slug t i = ok ("post-" ++ decimal i)` | A title with no ASCII letters or digits gets `post-<id>`. `decimal i` is `Nat.toDigits 10 i` as ASCII bytes. |
| T8 | `slug_lower` | `make_slug (upper t) i = make_slug t i` | Case does not matter. `upper` changes `a-z` to `A-Z` and keeps all other bytes. |
| T9 | `slug_idempotent` | `make_slug t i = ok s → make_slug s i = ok s` | The slug of a slug is the same slug. |
| T10 | `media_key_spec` | `media_key_ok k = ok b → (b ↔ k ∈ [0-9a-f]{64} "." ("png" ∣ "jpg" ∣ "webp" ∣ "gif"))` | Accepts exactly the keys that the server makes. Nothing that can leave the folder. |
| T11 | `reading_spec` | `reading_minutes w = ok m → m = max 1 ⌈w / 220⌉` | Exact formula. |
| T12 | `total_*` | For each function `f` and every input `x`: `∃ v, f x = ok v` | No panic, overflow, or out-of-bounds access, for any input. |
| T13 | `write_allowed_spec` | `write_allowed r o b ct u = ok x → (x ↔ r ∨ (o ∧ (¬b ∨ JsonType ct ∨ (u ∧ MultipartForm ct))))` | The CSRF decision. `csrf_cross_origin`: a write without the site `Origin` is refused. `csrf_body`: a write with a body passes only as `application/json`, or as `multipart/form-data` on the upload path. `csrf_read`: `GET` and `HEAD` always pass. |
| T14 | `escape_html_spec` | `escape_html s = ok t → t = escape s`, with `escape s = s.flatMap escByte` | `escape_no_special`: no `<`, `>`, `"`, `'` in the output. `escape_amp`: every `&` in the output starts `&amp;`, `&lt;`, `&gt;`, `&quot;`, or `&#39;`. `unescape_escape`: `unescape (escape s) = s`. |
| T15 | `client_addr_spec` | `client_addr p h = ok r → ClientRule p h r` | `client_addr_untrusted_peer`: an untrusted peer is always the result, so the header has no effect. For a trusted peer: the rightmost untrusted hop, or the peer if all hops are trusted. |
| T16 | `authorize_spec` | `authorize a s = ok d → (d = Unauthorized ↔ (a = Owner ∧ s ≠ Valid) ∨ (a = Agent ∧ s ≠ Valid ∧ s ≠ AgentToken))` | `authorize_owner`: an owner route allows only a valid session. `authorize_agent_token_not_owner`: the agent token never opens an owner route. `authorize_agent`: an agent route allows only a valid session or the agent token. `authorize_not_owner`: for Public, Session and Auth, `authorize` never gives 401, for every session state. The server calls `authorize` in the `Owner` and `OwnerOrAgent` extractors. A sign-in handler still gives 401 for a bad setup token or a failed passkey check: that is not a session decision. |
| T17 | `session_valid_spec`, `setup_token_usable_spec`, `setup_token_expiry_spec` | `session_valid n e = ok b → (b ↔ n < e)`; `setup_token_usable n e u = ok b → (b ↔ ¬u ∧ n < e)`; `setup_token_expiry n = ok e → n ≤ e ≤ n + 900` | A session is valid only before its expiry. A setup token works only if it is not used and not expired. A new setup token lives at most 15 minutes (exactly 15 if `n + 900` fits in an `i64`). |
| T18 | `youtube_id_spec` | `youtube_id u = ok r → (∀ i, r = some i → YouTube u i) ∧ (r = none → ∀ i, ¬ YouTube u i)`, with `YouTube u i = ∃ p ∈ prefixes, p <+: u ∧ i = len p ∧ IdAt u i` | Only an accepted YouTube address becomes a video. `youtube_id_plain`: the ID is 11 bytes of `A-Z a-z 0-9 _ -`, so it cannot leave an attribute or change the path of the player address. `prefixes_disjoint`: no accepted part starts another. |

T12 turns every "if `ok`" above into "always".

**Status (2026-10-07):**

| Theorem | Status | Lean |
|---|---|---|
| T1, T2 | Proved | `reveal_spec`, `reveal_iff` |
| T3 | Proved | `filter_public_spec` |
| T4, T5 | Proved | `make_slug_spec` (`ValidSlug`), `slug_charset` |
| T10 | Proved | `media_key_spec` (`keyShape`) |
| T11 | Proved | `reading_spec` |
| T12 | Proved for every function above. `escape_html` needs `6 · len ≤ usize::MAX`: a longer output does not fit in memory. | the `⦃ ⦄` form of each theorem |
| T13 | Proved | `write_allowed_spec` (`CsrfRule`, `JsonType`, `MultipartForm`), `csrf_cross_origin`, `csrf_body`, `csrf_read` |
| T14 | Proved | `escape_html_spec`, `escape_no_special`, `escape_amp`, `unescape_escape` |
| T15 | Proved | `client_addr_spec` (`ClientRule`), `client_addr_untrusted_peer` |
| T16 | Proved | `authorize_spec`, `authorize_owner`, `authorize_agent`, `authorize_agent_token_not_owner`, `authorize_not_owner` |
| T17 | Proved | `session_valid_spec`, `setup_token_usable_spec`, `setup_token_expiry_spec` |
| T6, T7, T8, T9 | Proved | `slug_plain`, `slug_fallback` (`decimal`), `slug_lower` (`upper`), `slug_idempotent` |
| T18 | Proved | `youtube_id_spec` (`YouTube`, `IdAt`), `youtube_id_plain` |

**Paint theorems** (`logbook-paint`, 11.9; Lean names in `proofs/Logbook/Paint/`, namespace `Logbook.Paint`). Each one also proves that the function returns `ok`. A canvas is valid if `1 ≤ w, h ≤ 4096` and `px.len = w · h`.

| # | Name | Statement |
|---|---|---|
| P1 | `flood_fill_spec`, `adj_iff`, `flood_fill_unchanged` | Fill With Color changes exactly the pixels in `Filled c x y color` to `color`. Every other pixel stays. `Filled`: `(x, y)` is inside, its color is not `color`, and the pixel is in its 4-connected region of the same color. `adj_iff`: a step is exactly a 4-way neighbor in the rows and columns. |
| P2 | `flood_fill_ok`, `stack_bound` | The fill ends for every input. The stack never holds more than `w · h` entries. |
| P3 | `line_points_spec` | The line starts at the clamped first point and ends at the clamped second point. It has `max(dx, dy) + 1` points, each an 8-way neighbor of the one before, all in the bounding box. |
| P4 | `rect_outline_spec`, `rect_outline_only` | The outline sets exactly the pixels of the rectangle that are less than `lw` from one of its edges. No other pixel changes. |
| P5 | `flip_h_twice`, `flip_v_twice` | Each flip, done twice, gives the same canvas. Any canvas. |
| P6 | `rotate90_four`, `rotate90_swap` | Four turns give the same canvas. One turn of a valid canvas swaps `w` and `h` and stays valid. |
| P7 | `invert_twice`, `invert_alpha` | Invert twice gives the same canvas. Alpha does not change. |
| P8 | `color_replace_spec` | The color eraser sets a pixel to `to` exactly when it is in the clipped rectangle and equals `from`. Every other pixel stays. |
| P9 | `clip_rect_spec` | A clipped rectangle is inside the canvas and inside 4096 × 4096. |
| P10 | `no_panic`, `invalid_unchanged` | All 25 public functions return `ok` for every input. The functions that change a canvas leave an invalid canvas as it is. |

Status (2026-10-12): P1–P10 proved. The proofs found one bug: `clip_rect` cast `cw` and `ch` to `i64` before the clamp, so on a 64-bit machine a value above `i64::MAX` became negative. It now clamps first.

**Not covered for Paint:** the undo history and the exported functions in `paint-wasm` (property tests and the `paint_ops` fuzz target), stretch, skew, `blit`, and `copy_region` beyond P10, and everything that Paint draws with Canvas 2D in the browser: ellipses, rounded rectangles, the round brush, text, the free-form mask, and PNG and JPEG files.

`Logbook/Axioms.lean` makes the build fail if any proved theorem depends on an axiom other than `propext`, `Classical.choice`, and `Quot.sound`.

**Not covered by proofs:** `render()` (property tests + fuzz), passkeys, SQL and route code (access matrix), the tools themselves (rustc, Charon, Aeneas, Lean). For T13–T17 the proofs cover the decision only. The server code that makes the inputs is not proved:

- T13: the method check, the exact `Origin` compare, the body check (`Content-Length` not `0`, or `Transfer-Encoding`), the path compare. A `Content-Type` value that is not visible ASCII counts as empty.
- T14: `head::escape` turns the `&str` into bytes and back. The result is valid UTF-8 because only ASCII bytes change, but no theorem states this. The proofs do not show that every page value goes through `escape`.
- T15: the `X-Forwarded-For` parsing and the trusted network check (`IpNet::contains`).
- T16: the cookie and `Authorization` parsing, and the session and token lookups in SQL. That each handler takes the extractor of its route's access level (access matrix test).
- T17: the SQL row read, the RFC 3339 parsing (a time that does not parse counts as expired), and the clock. Single use of a setup token relies on the atomic `UPDATE ... WHERE used_at IS NULL AND expires_at > now` in `register_finish`. The 30-day session lifetime is still set in SQL.
- T18: the line split and the trim in `logbook-render`, and the HTML that `render` builds from the ID. The ammonia filter checks the ID again (tests and the `render` fuzz target). The browser component checks it a third time with a regular expression.

**What the spike showed.** Aeneas handles every function in `logbook-core`, including loops over slices of structs with `Vec<u8>` fields. The Rust code keeps away from std helpers that Aeneas does not model: `u8::is_ascii_*`, `contains` on ranges, `Vec::is_empty`, and `Option::clone` (so `Post` has a hand-written `Clone`). The derived `Debug` and `PartialEq` of `Option` stay as generated axioms, because no verified function calls them.

**Setup:**

- `proofs/tools.sh` downloads pinned Charon and Aeneas release builds and checks their SHA-256. No Nix.
- The Charon version must match the `charon-pin` of the Aeneas build. Aeneas refuses files from another Charon version.
- Charon drives the Rust nightly in its `rust-toolchain` file (with `rustc-dev`, `llvm-tools`, `rust-src`).
- `proofs/extract.sh`: Rust → Charon → Aeneas → `proofs/LogbookCore/{Types,Funs,FunsExternal}.lean` and `proofs/LogbookPaint/{Types,Funs}.lean`. These files are generated and committed. `logbook-paint` calls no external functions, so it has no `FunsExternal`.
- `proofs/Logbook/*.lean` hold the theorems. `lean-toolchain` follows the Aeneas build. Mathlib comes from `lake exe cache get`.
- CI: run `extract.sh`, fail on a diff in `proofs/LogbookCore` or `proofs/LogbookPaint`, then `lake build Logbook`, and fail on any `sorry`.

### 7.7 Restore test

Per PR, `deploy/restore-test.sh` with `deploy/compose.test.yaml` (app + SeaweedFS as a local S3, because MinIO no longer publishes images):

1. Start with `ALLOW_EMPTY_START=1`. Create posts in all states, an image, a passkey.
2. `logbook check-backup` must pass (the nightly check, 6.12).
3. Stop the app. Delete its volume.
4. Start a new container without the flag on the same bucket.
5. Check: all posts, the image, the passkey, the access rules.
6. Point at an empty bucket without the flag → the app refuses to start.

### 7.8 Mutation testing

cargo-mutants makes small changes (`==` → `!=`, deletes `!`, replaces a body with `true`) and runs the tests. A change that no test notices is "missed": the code is not really tested.

Example: deleting a check in `reveal` that makes drafts public. Missed → add the test "a guest cannot see a draft".

- Nightly: `logbook-core`, `auth.rs`, `posts.rs`, `pages.rs`, `media.rs`, `uploads.rs`, `export.rs`.
- PR: `cargo mutants --in-diff`.
- `.cargo/mutants.toml` excludes logging and metrics.
- A missed mutant in `logbook-core`, `auth.rs`, `posts.rs`, or `pages.rs` fails the job.

### 7.9 CI

PR and push to `master`. A PR must pass before the merge. A merge deploys at once (6.13). All jobs run in parallel, each on its own machine:

1. fmt, clippy, deny.
2. Unit + property.
3. Integration + access matrix.
4. Playwright.
5. Restore test. It builds the release image, about 150 s of the 240 s. Caching the dependency build (cargo-chef) is open work.
6. Fuzz, 60 s per target, one job per target.
7. Proofs. Only when `crates/logbook-core/`, `crates/logbook-paint/`, `proofs/`, `rust-toolchain.toml`, or `ci.yml` changes. Otherwise the job is skipped, and GitHub counts it as passed.
8. Mutants `--in-diff` (not built yet).

Measured 2026-10-05: about 6.5 min with proofs (proofs 392 s, restore 241 s, fuzz about 150 s). Without proofs, the restore test sets the time (about 4 min).

Nightly: fuzz matrix (30 min per target), full mutants, `cargo deny` with fresh advisories. A crash or a failure opens an issue.

## 8. Content rules

- Plain, serious copy. The design carries the personality.
- No invented personal facts.
- No 88×31 badges.
- No Netscape.

## 9. Rejected ideas

- Black and yellow construction stripe. Rainbow WordArt. Ticker. Blinking text.
- Colored topics, badges, toolbar icons.
- Title "Eitan" (too plain). Title "~eitan".
- "Netscape" text. Sidebar badges.
- Invented details (board size, belt, WoW character, schedule).
- Export to the code repo, on a branch (6.10).
- Private posts in a public export, encrypted (key leak risk, metadata leak).
- Open-Meteo for the surf report. NOAA covers the one spot, with real buoy data.
- A dark Win98 theme (2026-10-05). Dark gray bevels look wrong: nobody saw Windows 98 that way. Dark mode is MS-DOS mode instead (11.1).
- A banner and auto-run commands in MS-DOS mode. The owner wants an empty prompt (11.1).
- Fira Code in MS-DOS mode. Its ligatures are not DOS.

## 10. Open questions

1. ~~GitHub, X, Discord handles.~~ GitHub `eserilev`, X `0xUncleBill`, no Discord (2026-10-05).
2. Now box content.
3. Final name.
4. Logo: keep the "E" with waves?
5. RSS: keep?
6. ~~Webring.~~ Removed (2026-10-05).
7. ~~Counter: real or fixed?~~ Real: unique visitors per day (4.8, PR #17).
8. ~~About page content.~~ Removed: the site has no About page (2026-10-05).
9. ~~Domain.~~ `unclebill.blog` (2026-10-04).
10. Words per minute: 220?
11. The exact MS-DOS font (IBM VGA 8×16, "Px437", CC BY-SA) instead of IBM Plex Mono for MS-DOS mode? It must be self-hosted.
12. A `www.unclebill.blog` redirect? Today only `unclebill.blog` has a certificate.

## 11. Planned work

Work that was discussed and decided, but not built yet. Each item names its state. Designs: the "Logbook Designs" canvas (artboards: Home with the Dark mode button, MS-DOS mode, Write in DOS EDIT, Start menu, Mobile: 2000 phone style). The design files use inline styles and Google Fonts. The build must not copy those (CSP, 6.9).

### 11.1 Dark mode = MS-DOS mode (PR 1) [built]

Light mode is the Win98 site. Dark mode is a full-screen MS-DOS prompt. Files: `static/js/mode.js`, `<dos-shell>` in `index.html` and `components.js`, the MS-DOS part of `logbook.css`, `e2e/tests/dos.spec.js`.

- **Toggle.** A toolbar button "Dark mode" with a black `C:\` icon, after Print. Accessible name: "Dark mode (MS-DOS)". It is a `<button>`.
- **One mode key.** `localStorage` key `logbook.mode` holds the view: `general` (Win98, light) or `night` (MS-DOS, dark). Phone mode (11.8) adds `phone`, on phones only. All storage access is in try/catch. If storage fails, a change lasts for the page only. No cookie: public responses never change per visitor.
- **First visit** is always `general` on a desktop, whatever the OS dark setting. A saved value that the device cannot show is ignored.
- **No flash.** `static/js/mode.js` is a blocking `<script src>` in `<head>`. It sets `<html data-mode="...">` before the page paints. Its `Mode` object reads and saves the key. A change fires `modechange` on `document`.
- **Back to Windows.** `WIN`, `EXIT`, and F10 save `general`. The toolbar button and "Restart in MS-DOS mode" in the Shut Down dialog (11.3) save `night`.
- **Screen.** Black, full width, text from the top-left corner (real DOS was never centered). Gray top bar: `LOGBOOK.EXE`, the host, the links `GITHUB` and `X`, and a real clock. The links use the bar font and color, with an underline. Hover and keyboard focus show them in inverse. The bar is one line. Below 520 px, the host is hidden. Text white `#f0f0f0`, headings `#ffffff`, dim text at least `#8a8a8a` (4.5:1). Faint scanlines and glow, off under `prefers-contrast: more`.
- **Font.** IBM Plex Mono 400/600, self-hosted, with `OFL-IBMPlexMono.txt`. No Google Fonts.
- **Start state.** Empty: only the prompt `C:\LOGBOOK>` and one dim hint line, "Type HELP for a list of commands. Type WIN to go back to Windows." No banner, no auto-run.
- **Commands** (case-insensitive):

  | Command | Result | Source |
  |---|---|---|
  | `HELP` | The command list. DIR is "list files". SURF is "get the swell report for Redondo Beach". | local |
  | `DIR` | Public posts as DOS files: an 8.3 name from the slug (`~1`, `~2` on a clash, in published order), `TXT`, word count as size, date, and the slug as a long-name link to `/posts/{slug}`. Then a dim hint: "To read a file, type TYPE and the file name. Example: TYPE <first file>". Grid rows, not padded spaces. | `/api/posts` |
  | `DIR <topic>` | The files of one topic. It goes to `/topics/{t}`. | `/api/topics/{t}` |
| `TYPE <file>` | The title, the byline (date, reading time, topic, "by Eitan Seri-Levi"), then the post body. Accepts the 8.3 name (with or without `.TXT`), the slug, or the DIR row number. | `/api/posts/{slug}`, `body_html` in `.dos-prose` |
  | `NOW` | The Now box, or "Nothing here yet." | `/api/now` |
  | `SURF` | Swell, period, wind, water, next tides, stale marks, NOAA attribution. | `/api/surf` |
  | `VER` | `Logbook DOS Version 6.22` | local |
  | `LINKS` | Two lines: `GITHUB  https://github.com/eserilev` and `X       https://x.com/0xUncleBill`. The address is a link. HELP: "show my GitHub and X links". | local |
  | `CLS` | Clear the screen. | local |
  | `WIN`, `EXIT` | Back to Win98 (light mode). | local |
  | `LOGIN`, `LOGOUT` | Passkey sign-in and sign-out. Owners have no footer link in DOS mode. | `Auth.*` |
  | other | `Bad command or file name` | local |

- **Safety.** Only `body_html` (sanitized by the server) goes into `innerHTML`. All other text uses `textContent`. Scrollback is capped at about 500 lines.
- **F-key bar.** Norton Commander style (white number, black label on cyan `#00aaaa`): F1 Help, F2 Dir, F3 Now, F4 Surf, F8 Mobile (phones only), F9 Cls, F10 Win. Sticky at the bottom of a `100dvh` layout, with `env(safe-area-inset-bottom)`. Keyboard F-keys work only while focus is in the terminal. Below 520 px: 4 columns, 2 rows, 44 px keys.
- **Phones.** The prompt row is a 44 px tap target. Input attributes: `autocomplete="off" autocapitalize="characters" spellcheck="false" autocorrect="off" enterkeyhint="go"`. Autofocus only with `(pointer: fine)`. DIR hides the size and date columns on narrow screens.
- **History.** Up and Down recall earlier commands.
- **Router.** In DOS mode, `/posts/{slug}` runs CLS then TYPE, `/topics/{t}` lists that topic, and `/about` shows the empty prompt at `/`. TYPE calls `app.go('/posts/…')`, so Back and shared links work. Tab titles stay as today.
- **Screen readers.** Output is `role="log"`. A long TYPE announces a short line ("Showing BLOCKACC.TXT") and moves focus to the title.
- **Tests.** Toggle and reload, DIR then TYPE, a deep link, Back, WIN, LINKS, the top-bar links at 390 and 1280 px, a 390 px layout, keyboard-only use, no CSP errors.

### 11.2 DOS EDIT for the owner (PR 2, after 11.1) [not started]

In DOS mode, `/write` looks like MS-DOS EDIT. It is a CSS skin on the existing editor, not a second editor. It reuses `<md-editor>`, `<post-files>`, the WASM preview, `Posts.*`, and the settings, topics and passkeys code.

- Blue `#0000aa` screen, gray `#aaaaaa` menu bar, white text, double borders, gray dialogs with a hard black shadow, IBM Plex Mono. No `#aa0000` text on gray (contrast).
- Every current control stays: title, summary, topic, tags, body, state radios, Save, Publish, two-click Delete, the image button and paste, the `*` unsaved marker, Ctrl+S, export, passkeys, site settings, topics.
- F-key bar: F1 Help, F2 Save, F3 Publish (applies the selected state), F5 Open, F6 Site, F7 Topics, F8 Now (the Now box editor, because the DOS home page has no Now box), F10 Exit to `/`.
- Panels (files, settings, topics, passkeys, now) open one at a time as a native `<dialog>` with `showModal()`: focus trap, Escape, focus return.
- The preview `.prose` uses DOS colors.
- Tests in DOS mode: open, save, a 409 from a second tab, an upload, a state change, dialogs with Escape.

### 11.3 Start menu [done]

The Start button in the taskbar opens a Win98 Start menu. Files: `<start-menu>` and the two dialogs in `index.html`, `<start-menu>` in `components.js`, the Start menu part of `logbook.css`, `e2e/tests/start.spec.js`. The toolbar button stays the main toggle for MS-DOS mode.

- **Start button.** A `<button>` with `aria-haspopup="menu"` and `aria-expanded`. It looks as before. It shows pressed while the menu is open.
- **Menu.** A raised gray box right above the taskbar. A navy-to-blue band on the left with "Logbook 98" in vertical text. Rows with 24 px pixel icons (inline SVG). The row under the focus or the mouse is navy with white text.
- **Items.** Programs ▸ (Accessories ▸ with Notepad and Paint, then Logbook), Documents, Home (`/`), Latest post (the newest post, the same `latest` path as the toolbar), Topics ▸, RSS feed (`/feed.xml`), a separator, Shut Down…. There is no About item. The app items are in 11.9.
- **Cascades.** Programs, Accessories, and Topics open one level at a time. Programs opens without Accessories. The menu always opens with all cascades closed. Only Topics scrolls, so the Accessories cascade is never clipped.
- **Topics ▸.** A submenu with the topic links of the page (`TOPICS`), in their order. Each goes to `/topics/{slug}`. On a wide screen it opens beside the menu and moves up so it ends above the taskbar. Below 520 px it opens inside the menu.
- **Keyboard.** Enter, Space, or Down on Start opens the menu at the first item. Up opens it at the last item. Up and Down move, with wrap. Home and End go to the first and last item. Right (or Enter) opens the cascade of the focused row and focuses its first item. Left and Escape close one level, and the focus goes back to the row of that cascade or to Start. Enter activates. Tab closes the menu.
- **Mouse and touch.** The highlight follows the mouse, and a cascade opens on hover. The other cascades of the same menu close. A tap on a cascade row opens or closes it. A click outside the menu closes it. A view change or a mode change closes it.
- **Phones (Win98 view).** The menu fits above the taskbar and scrolls if it is too tall. Rows are 44 px high.
- **Shut Down dialog.** A native `<dialog>` with `showModal()`: focus trap, Escape, and the focus goes back to Start. Title "Shut Down Logbook", a monitor icon, and the question "What do you want the computer to do?". Choices:
  - "Stay in Windows" (the default): closes the dialog.
  - "Restart in MS-DOS mode": `Mode.set('night')`, the same as the Dark mode button. The choice persists.
  - "Restart in phone mode": `Mode.set('phone')`. Phones only: on a desktop the choice is removed from the page.
  - "Shut down": the end screen.

  Buttons: OK and Cancel. A restart shows a black screen for 0.7 s first. With `prefers-reduced-motion` the mode changes at once.
- **End screen.** A full-screen native `<dialog>`, black, with "It's now safe to turn off your computer." in large bold orange (`#ff8c00`). The text shows after 0.8 s (at once with `prefers-reduced-motion`). Its label is "Shut down screen". A hint for screen readers only says "Press any key to return.". Any key, click, or tap closes it. The page stays at the same scroll position, and the focus goes back to Start. The saved mode does not change.
- **Tests** (`start.spec.js`): open and close (click, Escape, a click outside), keyboard navigation, one-level cascades on hover and with the keyboard, Paint from the keyboard, Notepad for a guest and Compose for the owner, Documents and Programs ▸ Logbook, Topics to a topic page, Latest post, Stay and Cancel, MS-DOS mode that persists after a reload, the black screen, the end screen and a key press back, no phone choice on a desktop, and the phone choice in the Win98 view of an iPhone context. `layout.spec.js` checks the open menu, the Topics submenu, the Programs and Accessories cascades, the dialog, and the end screen at 390, 768, and 1280 px.

### 11.4 Security proofs T13–T17 [done]

Each decision moves into `logbook-core` as a pure byte or integer function. The server calls it for the real decision, so the proof covers production code. Done: all five are proved (7.6). The proofs cover the decision, not the code that reads the request or the database (7.6, "Not covered by proofs").

| # | Function | Statement |
|---|---|---|
| T13 | CSRF decision (from `guard::csrf`) | A write (`POST`, `PUT`, `DELETE`) without the site `Origin` is always refused. A write with a body is allowed only as `application/json`, or as `multipart/form-data` on `/api/owner/uploads`. Reads are always allowed. |
| T14 | `escape_html` (from `head::escape`) | The output has no `<`, `>`, `"` or `'`. Every `&` starts one of the five entities. Un-escaping gives back the input. |
| T15 | Client IP selection (from `guard::client_ip`) | An untrusted peer is the result, and the header is ignored. A trusted peer gives the rightmost untrusted hop, or the peer. A visitor cannot pick the IP. |
| T16 | `authorize(access, session)` (from the route table and the `Owner` extractor) | Owner routes allow only a valid session. For Public, Session and Auth routes, the session never gives 401. |
| T17 | `session_valid`, `setup_token_usable` | A session is valid only before its expiry. A setup token works only if it is unused and not expired. Single use also relies on the atomic SQL update, which the proof does not cover. |

### 11.5 Remaining slug theorems [done]

T6, T7, T8 and T9 are proved in `proofs/Logbook/SlugExact.lean` (7.6). The property tests in `slug.rs` stay.

### 11.6 Content and small fixes [not started]

- The footer says "Last updated October 1, 2026", a fixed string. Show the date of the newest public post, or remove it.
- GitHub-style callouts (`> [!NOTE]`) render as plain blockquotes with the literal text. Add support (comrak alerts plus the sanitizer allow-list), or keep `> **Note:**`.

### 11.7 Operations [not started]

- **Recovery drill** (build step 8, 6.12): restore to a test VPS with `RESTORE_ONLY=1`, then check posts, images and passkey sign-in.
- **Mutation testing** (7.8): `cargo-mutants --in-diff` in CI, and a full run nightly.
- **Nightly workflow** (7.9): long fuzz runs, full mutants, fresh `cargo deny` advisories. A failure opens an issue.
- **Restore test speed**: cache the dependency build in the Docker image (cargo-chef), so the restore job takes less than 4 minutes.

### 11.8 Phone mode: the 2000 phone view [built]

On phones, the site looks and works like a monochrome phone from 2000: the page is the green LCD. Design: "Logbook Designs" canvas, artboard "Mobile: 2000 phone style". It is not a picture of a phone.

- **Default.** A phone opens in phone mode: `(pointer: coarse)` and a viewport 600 px wide or less when the page loads, with no saved choice. A desktop never shows phone mode or any switch to it. On a desktop, a saved `phone` is ignored, and the page opens in `general`.
- **Switching, on phones only.** Phone mode → Profiles: Phone (this view), General (Win98, light), Night (MS-DOS, dark). Win98 footer: "View: Mobile | Desktop". Win98 Shut Down dialog: "Restart in phone mode" (11.3). MS-DOS: the `MOBILE` command and the F8 Mobile key. The choice persists in the one mode key of 11.1: `localStorage` `logbook.mode` = `phone`, `general`, or `night`, in try/catch. On a desktop these switches do not render: CSS hides `.phone-only` unless `<html data-device="phone">`, and the `MOBILE` command gives "Bad command or file name".
- **Look.** Ink `#1d2b14` on a `#bcd193`–`#a6bd79` gradient (9.0:1 and 7.2:1, AAA). VT323 (self-hosted). A faint 3 px grid, off under `prefers-contrast: more`. Status row: signal bars side by side and rising, the time in the center, then a pixel GitHub mark, a pixel X mark, and a horizontal battery on the right. The two marks are links (GitHub `https://github.com/eserilev`, X `https://x.com/0xUncleBill`, `rel="me noopener"`, same tab). They show on every screen. Each mark is 18 px tall, in ink, on the pixel grid of the battery. Each link is a 44 × 44 px tap area. A tap shows the mark in inverse.
- **Standby.** "Eitan's Logbook", the logo as pixel art in a 1 px box (ink E and waves on clear LCD), a live clock and date. With an unread post: "1 new post", softkeys Read / Menu. Without: Menu / Posts. "Unread" is per browser (`localStorage`), against the newest `published_at`.
- **Softkeys.** Two plain words at the bottom of the LCD, left (main action) and right (Back). No border, no background, no arrow buttons. Each half is a 64 px tap area. A tap shows the word in inverse.
- **Menu.** One item per screen: a large pixel icon, the label, and the index number. Items: Posts, Topics, Now, Surf, Profiles, Games. Tap the icon to open. Swipe or tap the pixel arrows to move. Keys 1–6 open an item directly.
- **Lists.** Real links (`<a href="/posts/{slug}">`) in a `<ul>`, inverse video for the selected row. Topics filter the post list. An empty list says "No posts yet."
- **Reading.** The title, one meta line (date, topic, reading time, "by Eitan Seri-Levi"), and the real `body_html` (sanitized). The page itself scrolls: it is the only vertical scroll container, so a swipe anywhere on the screen scrolls the post. The status row and the post title stick to the top, and the softkeys stick to the bottom (with `env(safe-area-inset-bottom)`). ▲ ▼ keys page by 85 % of the visible height. "3/12" at the top right. A thin scroll bar, fixed on the right. The battery drains with reading progress. These come from `window.scrollY`. A new screen starts at the top. Standby, Menu, and Snake fit in `100dvh` and do not scroll. Options (left softkey): Top, Jump to section (from the post headings), Text size (Small 20 / Normal 24 / Large 30 px), Font (Pixel / Clean monospace), Copy link. Code blocks scroll sideways. Images are grayscale and tinted green.
- **Snake** (Games): 20×16 board, +9 per food, no wall wrap. Keys 2/4/6/8 on a 3×3 pad with 5 = pause, swipe on the board, arrow keys. It pauses when the tab is hidden. A full board is a win. A `role="status"` region reads the score and "Game over".
- **Keyboard (desktop testing, external keyboards).** Arrows and Page Up/Down, Enter = left softkey, Esc or Backspace = Back.
- **Routing.** `/` = standby, `/posts/{slug}` = the post (Back goes to the Posts list), `/topics/{t}` = the filtered list, `/about` = standby (at `/`). Softkey Back and browser Back do the same thing.
- **Unread.** `localStorage` `logbook.seen` holds the `published_at` of the newest post that this browser opened.
- **History.** Each screen change is a history entry. Screens without their own address (Menu, Posts, Topics, Now, Surf, Profiles, Games) live at `/` with their name in `history.state`. Read on standby adds Menu and Posts before the post, so Back goes to Posts. A screen opened from a shared link has no earlier entry. Then Back goes to its parent screen: a post to Posts, a topic to Topics, the others to Menu.
- **Build.** `mode.js` sets `<html data-mode="phone">` and `<html data-device="phone">` before paint. One `<phone-shell>` element (`static/js/phone.js`) sits next to the Win98 views. It uses the same data code: `Api`, `TOPICS`, `matchRoute`, and the `<blog-app>` router. All styles are in `static/css/phone.css`. The battery and the scroll bar change through CSSOM. No inline styles or scripts (CSP), no Google Fonts. `/write` and `/setup` keep the Win98 view.
- **Tests** (`phone.spec.js`, iPhone 13 context in Chromium): phone mode is the default, Read opens the newest post, Back, menu keys 1–6, Options and Jump to section, Snake start and pause, Profiles to General and Night and back, the GitHub and X links left of the battery on every screen, no horizontal scroll at 390 px, one scroll container (touch swipes at the edge scroll the page). A desktop context shows no phone mode and no switch to it.

### 11.9 Win98 apps: Paint, Notepad, Documents, Recycle Bin [built]

The Win98 view is a desktop with apps. Files: the apps layer, the app taskbar buttons, and the Programs cascade in `index.html`; `static/js/apps.js` and `static/css/apps.css` (always loaded); `static/js/paint.js` and `static/css/paint.css` (loaded with Paint); `paint-wasm` and `crates/logbook-paint` (the pixel core); `e2e/tests/windows.spec.js`, `desktop.spec.js`, `notepad.spec.js`, `paint.spec.js`. Design: the mockup "Logbook Paint" (no "view as" switch, no balloon tip).

- **Win98 view only.** CSS shows the icons and the app windows only under `html[data-mode="general"]`. A mode change hides them, and the keys of the apps do nothing in the other modes. A mode change shows the Logbook window again.
- **Windows.** Documents, Recycle Bin, Notepad, and Paint are fixed Win98 windows over the Logbook window. Each one has a taskbar button (only the icon below 620 px), Minimize, Maximize (or a double-click on the title bar), and Close. A click or the focus in a window brings it to the front. The other windows get a gray title bar. The title bar drags the window, which keeps 40 px on the screen. Below 620 px an app window opens maximized and does not drag. A maximized window ends at the top of the taskbar (`--tb-h`, measured with a `ResizeObserver`).
- **Logbook window.** It stays in the page flow, with the same z-order as the other windows. Minimize hides it. It is as tall as its page, up to the top of the taskbar. A longer page scrolls inside the window, with Win98 scroll bars (a checkered track, a raised thumb, arrow buttons), and the desktop never scrolls. A view change scrolls the window to the top. Maximize removes the desktop margins. Close hides it and its taskbar buttons (Home, Latest post, Notepad for the owner). Any view change shows it again: Home and Latest post in the taskbar, Logbook.exe, Start ▸ Programs ▸ Logbook, and a post opened from Documents.
- **Desktop icons.** Logbook.exe, Documents, and Recycle Bin, in a column on the left. Above 620 px the desktop keeps a 112 px column free for them. A click selects, a double-click or Enter opens, and a tap on a selected icon opens (touch). A drag moves an icon. Pointer events, so mouse, pen, and touch work.
- **Documents.** An Explorer window: each public post as `<slug>.md`, from `/api/posts` (the public API, so a guest sees only public posts). View ▸ Large Icons or Details (size estimate from the word count, "Markdown File", the publish date). A double-click or Enter opens the post in the Logbook window through the router.
- **Recycle Bin.** Drag a file or a desktop icon onto the bin icon or the bin window, or press Delete on a selected one. The icon shows a full bin, and the window lists the item. File ▸ Restore takes it out. File ▸ Empty Recycle Bin asks first (Win98 confirm box). Nothing is deleted or changed: the post, the file in Documents, and the desktop icon stay.
- **Notepad (visitors).** For the owner, Start ▸ Programs ▸ Accessories ▸ Notepad opens Compose (`/write`), with no message. Menus: File (New, Open…, Save, Save As…, Exit), Edit (Undo, Cut, Copy, Paste, Delete, Select All, Time/Date F5, Word Wrap, Set Font…), Search (Find…, Find Next F3), Help (About). Save writes a `.md` or `.txt` download (a `Blob` and `<a download>`). Open reads a local file. New, Open, Exit, and Close ask about unsaved changes (Yes, No, Cancel). The empty text area shows only the placeholder "Write in Markdown". Nothing goes to the server.
- **Paint.** The 16 Win98 tools, the tool options, the color box (left click: front color, right click: back color, double-click: Edit Colors), the text toolbar, resize handles, zoom and grid, and the menus File, Edit, View, Image, Colors, Help. Save writes PNG or JPEG (`canvas.toBlob` and `<a download>`). Open reads a picture (`createImageBitmap`) at its size, up to 4096 × 4096. Set As Wallpaper puts the picture behind the desktop. The wallpaper stays after a reload: IndexedDB `logbook`, store `desktop`, key `wallpaper`. If storage fails, the wallpaper lasts for the page only. Closing with changes asks first.
- **Paint core.** The picture lives in WASM memory (`paint-wasm`). Target 0 is the picture, target 1 the floating selection. The screen canvas is a copy of target 0 (`putImageData` on a view of the WASM memory, new after each call). WASM does pencil, lines, curves, polygon edges, the square brush, the eraser (`paint_fill_rect`), the color eraser (`paint_color_replace`), airbrush dots, fill (`paint_flood_fill`), rectangles, pick color (`paint_get`), flip, rotate (90° steps of `paint_rotate90`), invert, black and white, stretch, skew (numerator `round(tan(deg) × 1000)`), Attributes and the handles (`paint_resize`), select, move, paste, and commit (`paint_sel_copy`, `paint_blank`, `paint_sel_blit` with Draw Transparent as the key color), and Undo and Repeat (`paint_snapshot` before each change). Canvas 2D does the ellipse, the rounded rectangle, the round brush, the polygon fill, text, the free-form mask, and image files; the changed pixels then go back into WASM memory.
- **Loading.** Paint loads on demand: the first open adds `paint.css`, `paint.js`, and `logbook_paint.wasm`. Their URLs come from `<meta name="asset-paint-css|asset-paint-js|asset-paint-wasm">`, so they get the version hash (6.9). The WASM instance has an empty import object. Before the first open, nothing of Paint loads.
- **CSP.** No inline styles or scripts. Positions, sizes, and colors go through CSSOM. Text goes in with `textContent`; icons are SVG from a `<template>` or `createElementNS`.
- **Tests.** `start.spec.js` (11.3). `windows.spec.js`: taskbar buttons, focus and z-order, gray title bars, minimize, maximize, close, a drag, the Logbook window, a long post that scrolls inside the Logbook window above the taskbar, a mode change, and maximized windows at 390 px. `desktop.spec.js`: icons (select, open, move, touch), Documents lists the public posts only and opens one, the Recycle Bin (drag a file and an icon, Delete, Restore, Empty) with no change on the server. `notepad.spec.js`: Save downloads `.md` and `.txt` with the text, Open reads a fixture `.md`, Find and Find Next, unsaved changes, Time/Date and Word Wrap. `paint.spec.js`: nothing loads before the first open, pencil, fill, Undo and Repeat change the pixels, a selection moves, rotate, stretch, skew, and Attributes change the size, Save downloads a PNG (the PNG signature), Open loads a fixture PNG at its size, and closing asks about changes. `layout.spec.js`: the apps, the icons, and the cascades at 390, 768, and 1280 px.
