# rusttd6.com

The source of [rusttd6.com](https://rusttd6.com). It's static HTML in `public/`, with one stylesheet for the
site (`styles.css`), another for the docs (`docs/docs.css`) and a few small scripts. The pages work without
JavaScript, and there are no analytics.

Most pages are generated and committed as plain HTML, so edit the source below and run its script. An edit
made straight to a generated page is lost the next time the script runs.

| Page | Edit | Then run |
|---|---|---|
| Home | `public/index.html` | the builders for the pages that share its header and footer: news, progress, co-op and mods |
| Home, pictures and video | `build_showcase.py` | `python website/build_showcase.py` |
| Home, progress card, and `/progress/` | `progress.json` (see below) | `python website/build_progress.py` |
| `/whats-new/` | `news.json` | `python website/build_news.py` |
| `/coop/` | `build_coop.py` | `python website/build_coop.py` |
| `/mod-gallery/` | the [mod repository](https://github.com/blinkywink/rusttd6-mods): `index.json` and `upcoming.json` (also writes the Top Mods block of `/`) | `python website/build_mods.py --refresh` |
| `/docs/` | `build_docs.py`, `doc_snippets.py`, and `mods/FIELDS.md` for the field reference | `python website/build_docs.py`, twice if `mods/mod.schema.json` changed |

`site_shell.py` puts the home page's header and footer around the other pages, so the menu is only edited in
`public/index.html`.

## Preview

From the root of the repository, then open `http://127.0.0.1:4173`:

```sh
python -m http.server 4173 --bind 127.0.0.1 --directory website/public
```

`tools/tests/test_site_*.py` check the links, the pictures and that the generated pages are up to date.

## Hosting

GitHub Pages serves the site. Every push to `main` that changes `website/` runs
`.github/workflows/website.yml`, which builds the site with `build_pages.py` and publishes it. The build copies
`public/` and adds the security policy to every page as `<meta>` tags. The same workflow refreshes the mod
gallery from the catalogue on every deploy and once a day.

## Progress

`count_progress.py` fills `progress.json` from the recording folders and from the last
`tools/rec/compare.sh` run, saved in `regression_last.txt`. `progress_history.py` then adds the day's counts to
`progress_history.json` for the chart over time (`--from-git` rebuilds it from the full git history). The "whole
game" numbers in `progress.json` are rough estimates out of 10, written by hand.

## Pictures

Whole screenshots and clips of the running game, RustTD6 or BTD6, may be on the site. Files taken out of the
game may not: no sprites, models, fonts, sounds or data, and nothing cropped out of a screenshot. Pictures
shouldn't show account names or anything else personal. The exceptions are the drawn silhouettes and cursor
below, and the Pleeeease Monkey emote on the co-op link preview.

| Files in `public/` | Made by |
|---|---|
| `showcase/` | screenshots and a clip, placed by `build_showcase.py` |
| `hero/`, `decor/` | `build_hero_silhouette.py` and `build_decor.py`, silhouettes drawn from the main menu island |
| `cursor/` | `build_cursor.py`, traced from BTD6's hand cursor |
| `join.png` | `build_join_card.py`, the preview of a co-op link |
| `social.png` | `sh tools/site_social_card.sh`, from `social-card.html` |
| `mod-gallery/icons/`, `mod-gallery/shots/` | copied from the mod catalogue by `build_mods.py` |

The speed chart uses `perf_sample.json`. It stays off the page while that file says `"sample": true`.

## Fonts

Luckiest Guy (headings), Inter (text) and Comic Neue (the wordmark, where Comic Sans is missing) are hosted on
the site. The full fonts are in `fonts-src/`, and `python website/build_fonts.py` cuts them down to the
characters the site uses. `InterVariable.woff2` comes unchanged from the `@fontsource-variable/inter` package.
Their licenses are in `public/fonts/`: Apache 2.0 for Luckiest Guy, SIL OFL for Inter and Comic Neue.
