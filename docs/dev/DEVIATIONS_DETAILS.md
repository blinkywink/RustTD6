# Deviations: technical details

The list of intended differences is [DEVIATIONS](../DEVIATIONS.md); that file decides. These are
implementation notes moved out of it on 2026-12-23, under the same headings. They are as written at
the dates shown and may be out of date: check the code. Section numbers inside them refer to the
old file.

## In a match

- **Show Performance Stats** (Advanced > Interface, off by default, 2026-12-08): in game, a translucent
  panel under the lives and cash (BTD6 has no such overlay) with the frame rate now / 5 s average /
  high, the 1% and 0.1% lows, frame time min / avg / max, the main thread's and the simulation's
  ms per frame, the process's CPU use (share of all cores) and memory (working set; peak resident
  size on macOS), bloon / projectile / tower counts, and a 3 s frame-time graph (slowest frame per
  25 ms, sim share in blue, lines at 60 and 30 FPS). Numbers refresh 4 times a second; hidden
  under full-screen menus.

## Memory failsafe (2026-11-01)

- In the sandbox, the bloons are cleared with a message when the game holds too much memory, when it's large
  and the PC is nearly out, or after 3 frames in a row of over a second. Sending 10,000 ZOMGs froze Windows and left
  the display at 60 Hz with broken scaling until a restart.
- In every mode, the process has a hard memory limit of half the PC's total commit (6 to 16 GB). Past it the
  game crashes, instead of taking the PC down.

## Mods

- **Mod versions** (docs/dev/research/mod-versions.md): as in 58.2, a newer version is never
  installed by itself; the Mod Manager button's pip, the row's Update and the Content Browser
  card's update pip show it, and the player takes it (the old version is not kept). Differences:
  RustTD6 has no signed NK account query, so a newer version of a downloaded NK mod is found only
  as the game also finds one, from its Content Browser card or page (remembered across launches);
  RustTD6 catalogue mods (ours, not in the game) are checked against the catalogue's index.json at
  start and when the Mod Manager opens (at most once a minute), and their row's Update installs the
  new zip directly (size and SHA-256 checked) instead of opening a page. The Content Browser card
  no longer shows the version (the game's doesn't; its page does, "v4, 58.0").

- **Auto-update Mods** (Advanced, on by default, 2026-12-16, owner's decision; the game has no such
  setting): 5 seconds after the game opens, and when the Mod Manager opens (at most once a
  minute), a background job updates catalogue mods to index.json's version (size and SHA-256
  checked) and each imported Content Browser mod to its newest version: candidates are the mods
  index's newest entries with the same name, each fetched with the card / page call (the package
  from NK's CDN), one request at a time at least 1 s apart; the newest with the same manifest id and
  a higher version is taken as the page's Update takes it (old package deleted, re-imported, on /
  off and order kept). It never runs during a match or in a co-op room (it stops between files if
  one starts; the import waits until it ends). Mods made by hand are never touched. No notice (the
  game has no matching toast); the page's version shows the new one. Off: pips and Update only.
  58.0's Perks button there is Social Season Perks, removed with Social Seasons (section 10).

- The Mods page (58.0's Mod Manager button on map, difficulty and mode select, beside Change Hero;
  and the home screen's Mods button opens RustTD6's own screen, below) opens on **58.0's own Mod Manager popup**, built from its
  prefab (ModManagerUI / SubscribedModItem, exported by setup): the title, "Mods at the top of the
  list will be applied first", All Mods, a row per BTD6-format mod (imported from BTD6's saves, a
  community download or RustTD6's Mod Editor) with its icon, name, Enable toggle, move up / down
  and, for a mod made in RustTD6's editor, Edit; OK and the dimmed background close it (Back
  returns to the screen it came from). Differences: All Mods switches every mod that can be on
  on or off (the game keeps each mod's choice under a master switch); the list order is saved in
  `<install>/mods/.mod_order.json` and the game data applies enabled mods in that order (mods
  not in it after, by id), while two mods setting the same value still can't be on together;
  rows have no like heart, cosmetic slot or expandable parts list (no NK account or per-part
  switches); a mod RustTD6 can't apply shows the game's notice pip and a
  greyed toggle (its reasons in plain words come with the pip's popup; pressing a row does nothing: the
  game's page behind a row is a Content Browser page); while the import runs a status strip with
  a spinner, the seconds so far, the importer's last progress line and the mods waiting tops the
  list, and if the import failed it says why and to press Reload Mods. Messages show on the
  sub-header strip. 58.0's all-mods switch in the extra settings (next to Double Cash / Fast
  Track) is kept: it shows with Show Mods Button (CanSeeMods), unticking it (saved as
  `advanced.all_mods_off`) stops every mod applying while each mod's own enabled state is kept
  (`modding::enabled` is empty; the Mod Manager keeps showing the selection via `modding::selected`)). The Mod Manager popup's All Mods toggle is the same flag (as in 58.0: SetService binds it to AllModsOn). Matches that bring their own mods (challenges, Custom, co-op rooms) still apply them.

- Mods can also be made in RustTD6 with 58.0's own Mod Editor screens (docs/dev/MOD_EDITOR.md),
  opened from 58.0's Creator Hub (below; no 2,500 Monkey Money unlock) or **Edit Mod** on a mod
  made there. It saves BTD6's own package format into `<install>/mods_btd6_created`, which
  the BTD6 mod import reads, so a mod lists, switches on and goes to co-op as any other. Phase 1
  differs from the game's editor: towers, bloons, Powers and Monkey Knowledge only (round sets show
  read-only on the Rounds rail; no quests or Advanced editor); Powers and Knowledge use the tower view's layout (portrait
  and parameters) rather than their own views; bloons use 58.0's bloon view (ComponentBloonView:
  name, variant label, icon, variant chips) without its cash-per-pop, camo / regrow / fortified
  and immunity fields, children and visual states, and the browser lists each variant as its own
  tile (docs/dev/research/mod-maker-ui.md); Weapons and Abilities have selectable lists
  but no sub-tower or support tabs; the value editor has
  Set / Add / Mul and Cascade All / Direct / Isolate but no linked-changes inspector, cascade
  filter, clamps or priority; Effects offer the ready-made seeds of each weapon's projectile,
  weapon and emission (no display, knowledge-link, added weapon / attack seeds); no Icon Studio
  (the Mods icon stands in), sharing, publishing, Play / Sandbox test buttons, version history,
  duplicate, import / export. Names show from the game's localization where it has them. The side
  panel's Mod List also shows what the import made of the mod (each changed value before and
  after, or why it can't apply yet).

- **Content Browser Maps tab (2026-12-09):** lists NK community maps (from the community maps index, else NK's public newest / trending / mostLiked lists: names and codes only, no like or play counts). A card downloads the map and opens the difficulty and mode choice on it, as MapPanel.OpenPlayScene does. Each visible card's plays, win rate, upvotes, creator and preview come from NK's public map API per card (bounded parallel downloads and a disk cache). The cards are the game's map card (ContentBrowserMapPanel; the challenge card when setup hasn't extracted it). Maps play on RustTD6's own picture of the map (renderer/src/custom_map_render.rs: base terrain, areas, paths and stamps; corner sprites and props not drawn yet).
- **Browse Mods** (now Social's Custom Content > Play, see 14) opens 58.0's own **Content Browser** (ContentBrowserUI and its mod card
  ContentBrowserModPanel, exported by setup) on its Mods tab: Content Browser / Library tabs
  (Library: installed and favourited mods), the "Code / Search..." field (a 7-letter code or Mod
  share link opens its preview, other text searches the rows loaded so far), the sort dropdown (a press steps through Most
  upvoted / Most played / Newest: the published lists' orders, not NK's flavors; no Most played on
  the Mods tab, as NK counts no plays for mods), Refresh,
  Create (the Creator Hub, below), pages of 8 cards with the Icon Studio icon, name, maker and
  upvote count and the installed tick, and Page X of Y. The list loads in chunks of 96 as the
  player pages (the searching spinner while a page's chunk comes). The **Maps** tab is the Maps
  tab above and **Challenges** the Challenges tab below (both dimmed and inert only when setup
  hasn't extracted the challenge card); **Odysseys** shows an empty list that says "RustTD6 does not
  support Odysseys yet." Left out (no NK
  account): advanced search, the mod type filter, voting, mod avatars and banners,
  accolades, Nexus, curation and Continue. Pressing a card opens the game's own mod page over the
  browser (ModPackageView, as ModPanel.OnOpenClicked shows a published mod): the name, Icon
  Studio thumbnail, description, Mod Info with the version, upvotes and the share code (Copy puts
  it on the clipboard), Content and Add (Update for a downloaded mod's newer version, Select for another version of it; Remove once added; Back closes it). Differences: Content
  shows one item per kind the package changes with its count (Towers: 16, Bloons: 21, Round sets:
  1) rather than each changed entity; the maker's name shows only when the published list has it;
  the avatar, likes, favourite, stats, report,
  version history, Preview and Play (the game's editor session and NK account) are left out.
- The Content Browser's **Challenges** tab (2026-12-08; renderer/src/community_index.rs) lists
  BTD6's community challenges with the game's own challenge card (ContentBrowserChallengePanel:
  the map's art, name, upvotes, Play) from the maintainer-published per-sort lists (Newest / Most
  played / Most upvoted, 5,000 each), loaded 96 at a time as the player pages. The card's maker
  line shows the creator name and avatar when available from the public profile. The
  public data also supplies the win rate and like count. Favourites save locally.
  Voting, accolades and the completed tick require account data. "Code / Search..." takes a
  challenge's code or join.btd6.com/Challenge link (opens it) or searches the rows loaded.
  Pressing a card shows the game's ChallengeRulesScreen over the browser (towers with counts and
  paths, starting rules, rules, modifiers) filled from Ninja Kiwi's public Open Data
  (data.ninjakiwi.com/btd6/challenges/challenge/<code>: no account), with a line for its mode,
  map, plays, upvotes, win rate and code, and Play; Back closes it. Play (on the card or the
  rules) starts the challenge solo with its rules applied as the co-op Custom match applies the
  Challenge Editor's (game/challenge.rs); "any hero" is the hero picked. Library lists the
  challenges opened before. A challenge is fetched only when opened or played, one request at a
  time, never two within 5 s, and kept in `<install>/community_challenges/<code>.json` (not
  fetched again within 20 minutes; used offline). Differences: a difficulty and mode game.json
  has no model for (e.g. Medium Deflation) and a map RustTD6 lacks are refused with the reason;
  the powers' own counts, Instas, double cash and the seed have no rule here (disablePowers
  does); a challenge earns no map medal or Monkey Money; no daily challenges, no creating or
  uploading challenges.
- The Mod Manager's notice pip opens the game's play-blocked popup as the game does
  (ModItemView.ShowPlayBlockReason: PopupScreen.ShowOkPopup with no title, the reason and OK), with
  the game's own text: "This mod needs a newer version of the game." when the import says it
  needs a newer BTD6, else "This mod has errors and cannot play." (RustTD6 blocks a mod it can't
  reproduce exactly too, where the game would play it; the mod's page says why in plain words).
- The Content Browser's Create (and Create Mod on RustTD6's screen) opens 58.0's own **Creator
  Hub** (CreatorHubUI, exported by setup), as ContentBrowser.OnClickCreate does on the Mods tab:
  the rail of creation kinds with Mods selected ("N drafts", "Last edited ..."), the Continue
  card for the last saved mod ("CONTINUE - LAST EDITED ...", its name and asset count, Edit Mod)
  and the draft grid (New, the drafts with when each was saved, More), with CreatorHubText's
  own wording and age steps. The drafts are the mods made in RustTD6's Mod Editor (their files'
  save times), an asset is an entity the mod changes; Edit Mod, a draft or New opens RustTD6's
  Mod Editor and closing it comes back to the hub; Back closes it. Differences: Challenges /
  Odyssey / Maps show dimmed with no drafts; choosing one shows a line saying RustTD6 doesn't save
  challenges / support Odysseys / the Map Maker yet; More pages on through the drafts
  instead of opening the full library list; thumbnails are the game's loading image (no Icon
  Studio yet); Play Mod, sharing state, deleting a draft, accolades, Nexus and the info popup
  are left out.
- The community list (below) is also on RustTD6's screen's Browse Mods section, reached from a
  Content Browser card; it has a code field and Add (a 7-letter code, or a
  join.btd6.com/Mod/<code> link, read as BTD6 reads it). Add downloads that one mod from Ninja
  Kiwi's public content server (the same anonymous CDN request BTD6 makes; no NK account, session
  or login), keeps it in `<install>/mods_btd6_community/<code>.json` (RustTD6's own folder, not
  BTD6's saves) and imports it like a Mod Editor mod (greyed with the reason when it can't be
  reproduced exactly); it then lists in the Mod Manager. Remove (its page) deletes the download and its imported mod. There is no
  like / report / live search: BTD6's list comes from NK's signed account API, which RustTD6
  doesn't use (the list's search and sorts work on the published copy below). A code is fetched at most once per 20 minutes (cached with its ETag), one request at
  a time, only on Add. The card shows the package's name, version, game version and description;
  the maker's name (BTD6 looks it up through the NK account service) isn't shown. The browsable
  list is a maintainer-published copy of the search listing (per-sort chunks: names, counts,
  dates; loaded as the player pages), not NK's live search; each visible row's package (description, version, what it changes, the Icon
  Studio icon) is fetched from the same CDN as rows scroll into view (at most 2 at a time, not again
  within 20 minutes). Icons are composed on the CPU from the player's own extracted art
  (renderer/src/mod_icon.rs, a port of ModIconRenderer); text styles use the dumped TMP materials,
  and StickerArt's large-sprite downscale and the exact fade radius are not modelled
  (docs/dev/COMMUNITY_MODS.md).

- A mod (api 2) can set the world camera, a mouse look and a pointer lock (mods/README.md,
  "Camera"; 2026-12-10). While one is active the pause menu shows a plain **Reset camera** button
  in its top-left corner (not in BTD6's PauseScreen): it shows the stock camera until the mod sets
  the camera again. While a mod holds the pointer lock the hand cursor isn't drawn and the
  pointer is the map view's centre.

### Crosspath modding and Ultimate Crosspathing (2026-12-11)

- Mods can change the upgrade rule (`upgrade_rules`: how many paths, how many past a tier, an
  upgrade cap, with separate limits for Powers Pro towers and named towers) and generate the
  upgrade states the game lacks (`generate_tiers`), and can offer their own number settings for
  their content to use. With no mod enabled the 5-2-0 rule and the game data are unchanged.
- `mods/ultimate-crosspathing` is RustTD6's version of doombubbles' Ultimate Crosspathing for
  BTD6: up to 5-5-5 with a Max Tiers setting (7 to 15, default 15), Powers Pro towers capped at 9
  upgrades and the Beast Handler kept to two paths. It ships in the repo but isn't installed by
  default. A generated state inherits its left parent's model, and upgrade prices
  and paragons are as in the base game. The BTD6 mod's path-priority table and merge rules are
  copied as data; the original builds new states by deep-merging the game's own models, which
  this follows on RustTD6's tower data.
- 2026-12-12: the merger implements the BTD6 mod's main DeepMerging rules (same-part matching,
  more-shots emissions, shallow projectile merges, bloon property AND, flags either parent turns
  on, attack ranges), and its post-merge fixes ship as mod data (`fixes`): Spike Storm throws the
  tower's own projectile (a 5-5-5 Spike Factory's Super Mines), Supply Drop and Bomb Blitz fire
  once, Crow's Nest camo, Advanced Intel shared range, Banana Salvage auto-collect, Sun Temple
  facing, Plasma Accelerator beam size and one line attack, and the Ice Monkey's slow zone at
  range + 5.
- 2026-12-12 (later): fixes now run once every state is made, as the BTD6 mod runs them when its
  towers load, and new states look like the vanilla state their left parents come from (the
  mod's merge copies the left parent). More of the mod's fixes ship as data: seeking projectiles
  lose a merged path, MOAB Glue's MOAB filters and glue lengths, Marketplace and Monkey Bank cash
  paid at once, MOAB Mauler cluster damage, Destroyer cannon rates, Aircraft Carrier facing,
  Mermonkey's trance picker, Bloonscrapper top path shredding and its scrap mode (held bloons when
  another path is 3+, the mod's default), Super Monkey Beacon lengths and strike delays, Monkey
  Boost Pro cooldown and lengths, and Tech Bot Prime's NEUR0.MAP and Drone Ambush. Banana Salvage
  auto-collect now sits on the bottom path's tier 2.
- Windows data audit against [upstream ff0f451](https://github.com/doombubbles/ultimate-crosspathing/tree/ff0f451).
  A qualified state name used to stop the merge at its root. Parent states now merge even
  when their names differ. Nested list items still use their own identities. The priority
  table agrees with Towers.cs. Generation includes the separate Powers Pro tables.
  On this extract the mod generates 4,104 regular states and 270 power states.
- Ring of Fire keeps a linked projectile's emission and converts extra shots to damage.
  Mod Helper counts weapon slots across all attacks. Destroyer divides intervals
  4 and 5 (zero-based) by five after merging. These are cannons on 3-3-0 but can
  be other weapons on carriers. The upstream rule still targets those positions.
  Carrier weapons use display facing with the extracted aim offsets. The plane spawner and its
  three-plane filter already agree on BuccaneerPlane at both carrier tiers.
- MOAB Glue clears the extracted tag exclusions and synchronizes slow and attached effect
  durations. The export drops modifier names, so unnamed modifiers are identified by tag,
  reset flag and effect ID. The 5-0-3 Boomerang has straight travel and retargeting without
  a follow path. Storm Tremors and Reverberation are top upgrades 2 and 3 (zero-based
  PowerProUpgradeModel tiers 1 and 2).
- Bloonscrapper alternate attacks use the bottom path's weapon, replay the other vanilla
  crosspaths, then apply later matching weapon and filter changes. A missing alternate
  uses the next available firing template. Holding mode preloads scrap projectiles and
  gives the cash ability a zero-recovery loan like Monkey-Nomics. The extracted cash
  multiplier is 1. Generated auto banks collect on reaching capacity during production
  and deposits. Existing vanilla states retain their ordinary collection timing.
- The offline comparison in `tools/rec/compare_uc.py` reads the upstream loader field
  order and binary tables. The mod now distinguishes attacks with different displays,
  preserves the left projectile prefab and remaps attachments after attack list changes.
  Weapon intervals compound on equal changes. Range calculations round to single
  precision, and the minimum attack range is applied after all descendants are built.
  Beacon 2-1-2, 2-1-3, 3-1-2 and 3-1-3 use the upstream table's 120-second cooldown
  as an explicit data correction.
- **Remaining differences and limits.** RustTD6 flattens effects and flags, losing some
  Unity behavior names, types and ordering (including Create...On models). Matching
  display references does not verify animation timing, attachment transforms, target
  providers, display text or exact carrier angles. The upstream cannon fix itself
  leaves carrier attack angles as a TODO. There is no Elite Sniper target supplier
  to remove. Scrap Mode now selects holding (0) or collection (1). See
  `docs/dev/TO_TEST.md` for the scope of the model comparison and in-game checks.

## Account, profile, Monkey Money, everything unlocked

- **Custom profile picture and banner** (2026-12-16, owner's request; BTD6 has only its own cosmetics):
  the profile's avatar and banner pickers have one extra **Custom** slot, first (top left); empty, it is
  an outline of the slot with a plus (tools/assets/make_custom_slot.py). Clicking an empty one opens the system file dialog (PNG or JPEG, on Linux also WebP; GetOpenFileNameW on Windows, NSOpenPanel on macOS; on Linux the desktop portal's FileChooser over D-Bus, then zenity, then kdialog when there is no portal); the picture is centre-cropped and
  resized to the game's own size (avatar 360x360, banner 1536x192) and saved as a PNG of at most
  64 KiB (custom_avatar.png / custom_banner.png in the data folder, and in picture_cache/ by hash;
  too big a PNG gets fewer colours, then fewer pixels, until it fits). It is selected and
  confirmed like any avatar; click the selected slot again to replace it (a new picture replaces the old one).
  In co-op the room entry lists the pictures' hashes (optional `avatar_pic` / `banner_pic`, left
  out when none, so older clients read the entry as before); the others fetch them by hash
  (Wire::AssetRequest / AssetChunk: a guest's from the host, the host's copy of a guest's from that
  guest), over 64 KiB or not matching the hash is refused, and keep them in picture_cache/ (64 at
  most). They show where the game shows that player's banner (lobby, victory screen) and avatar
  (their profile). **Show Other Players' Custom Pictures** (Advanced > Interface, on by default):
  off shows the default avatar and banner for others; yours always shows. Code: custom_picture.rs,
  coop/src/pictures.rs.

- A local profile stores name, rank, stats and separate solo/co-op map medals. Rank is the
  game's (2026-11-30): each round's account XP, the RankInfo thresholds and veteran ranks, one
  Level Up screen per round end (the game pauses) or home screen visit, and each rank's reward
  (a knowledge point or Monkey Money, with its screen). Rank rewards that unlock a tower set or a
  hero have no screen: everything is already owned. Profiles from before keep their XP and get
  the ranks it reaches at once, with those ranks' knowledge points less the items learned (no
  Level Up screens or Monkey Money for them).
- Settings/Profile supports renaming and confirmed reset of local progression. Reset keeps
  the name, settings, installed mods and extracted assets.
- The profile panel (2026-11-30) is built from the game's SetNamePopup pieces (blue panel, title
  banner, input field, long buttons) and confirms on the CommonPopup. Its Backup copies
  local-profile.json, tower-xp.json and settings.json into a dated folder under Documents\RustTD6
  Backups and shows where; Restore lists those backups newest first and, after a confirm, backs up
  the current state and loads the chosen one (settings apply after a restart). Local only.
- The legacy setup DLL may seed a fresh local profile with the loaded game's display name only.
  It must not copy credentials, sessions or official account progression. RustTD6Setup.exe
  doesn't run inside BTD6, so it can't read that name: BTD6 keeps no plain or decryptable local
  copy of it (Profile.Save decrypts but holds no display name).
- Standard unmodified map wins award medals; challenge/custom/modded sessions do not.
  Black CHIMPS requires verified no-retry tracking and is not awarded by this prototype.

- Every Trophy Store item is owned, all always shown: nothing is hidden, nothing says Limited Time,
  there are no prices or trophy count, and quest / Nexus items are owned too. Items start off and
  can be enabled and favourited; enabling one turns off the others of its kind, as the game does. So far MOAB-class bloon skins (the bloons drawn), the
  all-bloons pop effects (each pop's effect and, for the items that have them, its sounds), bloon decals (hats, beards... drawn on the bloons
  like the glue and ice overlays) the Monkey Village flags (beside each Village, placed by its
  tiers as the game places them) and the placement / upgrade effects (all monkeys' Bats, Ghosts...,
  each hero's own for its default look) and the towers' projectile skins (Snowballs, Pumpkins,
  Candy Canes... the projectiles drawn, and their explosions) and pets (each walks around its
  tower as the game's Wander does, with their place and idle sounds) and Power skins (the placed traps,
  mine and crate, the Road Spikes piles, the Power towers' looks and portraits, the Powers' icons and effects) the towers' item sounds (Snowflakes' placing and upgrade sounds...) and co-op emotes (the 42 shown on
  the screen: the co-op panel's emote button lists the enabled ones, a click shows it at your spot for
  everyone; the full-screen ones (Disco Ball, Rainbow, Confetti...) play their effect over the map's middle for their duration. Yeehaw shares Happy Holidays' id in the game's data, where it plays Happy Holidays, so here it isn't listed separately) and heroes' Place & Upgrade items (their effects and sounds, the hero appearing only once the effect's reveal delay has passed, and their own placement and upgrade animations: Pat's Super Jump, Striker's Paradrop, Quincy's Spec Ops, Ezili's Glyph) change the game; the Pinata BAD's pop and the other items don't change anything in game yet. Items for a skin our heroes can't
  wear (Cyber Quincy, Biker Bones...) never apply. Where two enabled skins cover
  the same bloon (an all-MOABs skin and a BAD skin), the game uses the one enabled last; here the
  one whose item id sorts last wins.

- Insta Monkeys are earned and collected as in the game's map games (every 100th round completed,
  one random Insta Monkey by the map's difficulty, with its Insta-Monkey! screen; single player
  and co-op, into the local profile) and browsed in the Powers page's Insta Monkeys tab with the
  game's completion borders, but they can never be placed or used: there is no in-game Insta
  menu and no buy button. The gift's random draw is not the game's UnityEngine.Random sequence.
  In co-op the screen waits for the home screen (a co-op match can't pause).

## Maps, modes, custom match and bosses

- RustTD6's own map
  saves (one per map, written as each round is won, docs/dev/research/saved-games.md) can be
  continued; they hold only the part of BTD6's MapSaveDataModel RustTD6 models so far (bloons and
  projectiles on screen, mutators and most behaviour data are not kept). A save made with another
  build, game data or Monkey Knowledge shows a short note instead of loading; one made with another
  mod setup asks (our CommonPopup: the save's mods, downloaded from the mod catalogue if needed,
  or the current ones, with a warning that this can break the game). Choosing the save's mods
  switches the enabled mods (they stay switched after the match).

## Custom Match, single player (2026-12-17)

- Not in BTD6: the map select screen has a Custom Match button (bottom right, a brown-rimmed map
  icon; Advanced > Main Menu > Custom Match Button hides it, on by default). It opens the co-op
  Custom rules editor (rules, sliders, towers, modifiers, mods; Map and Custom Map buttons choose
  the map) for a solo match in Medium Standard, then plays it as a community challenge plays
  (no map medals or Monkey Money). In the editor the mods row sits first, above the rules'
  sliders, as one compact strip.
- Its mods are its own: the match plays with those mods or none, never the player's.
- One save slot for it (`saved-games/_custom_match.json`), apart from the per-map saves, written as
  each round ends: the rules, the map or custom map and the mods with the usual match data.
  Continue Custom on the map select screen brings the whole setup back with no mod choice. Starting
  a new Custom Match while one is saved asks "Overwrite save?". Docs: docs/dev/research/saved-games.md.
- Custom rules editor (co-op and solo) keeps the game's challenge editor layout: its map panel (picture, name, plus button; click opens the map picker) with our Custom Map button under it, our mods strip right under the rules, then the game's monkeys, sliders and modifiers. Presets and Save sit top left (ours): Presets opens a list (apply on click; the applied one is green with Save; Rename and Delete per row; Save current as new), saved in `custom_presets.json` in the profile folder, shared by solo and co-op (only the host edits). A preset's mods that aren't installed are offered for download from the mod catalogue; ones the catalogue lacks grey the row.
- Per-match mod settings (ours): a mod with RustTD6 settings gets a gear (the game's SettingsBtn) on its tile in the Custom rules editor's mods strip, opening its Mod Manager settings for that match only (Challenge::mod_settings, saved with the match and in presets; Use My Settings drops them). The player's own Mod Manager settings never change; in co-op only the host edits them. In a co-op Custom room, a player whose hero the rules leave out shows the no-hero icon (OdysseyNoHeroIcon) in the lobby and can't place that hero; their hero isn't switched.

## Bosses in co-op rooms and custom matches (2026-12-22)

- A boss is part of the match rules (`Challenge::boss`: family, Normal / Elite, the tiers' rounds),
  so every peer builds the same boss game from the room state. BTD6 has co-op boss events too, but
  ours aren't its online ones. The boss event's play panel's Co-op button opens a co-op room hosted
  here on the event's map, with its mode and rules and the boss. A boss the data on this computer
  lacks (Diamondback before the update that brings it) says so instead of starting a game without it.
- The Custom rules editor (single player and the co-op room: host edits, guests see it greyed)
  has a Boss option in the free room right of Special Conditions and Round Set: a "Boss" checkbox
  and an "Elite" one (the editor's own SpecialConditionAutoToggle box), and under them a dropdown
  (Special Conditions' own, with its list) of the bosses the data has, each with its picture
  (BossData normalBtn / eliteBtn). Off, or on with none chosen: no boss. A boss gets
  BossBloonManager's default spawn rounds (40, 60, 80, 100, 120) and its round set, as the boss
  events play it, unless another round set is picked; turning Boss off gives Round Set back.
  Presets and Save keep it, Reset clears it. The game's Round Set dropdown shows the match's round
  set ("Default", a boss's or a mod's) and holds the mods' round sets too.
  A boss game is won once the last tier's boss before the end round is beaten, as
  BossBloonManager does.
- Boss event screen: the reward boxes stay empty (everything is unlocked, there is nothing to
  win); a tier beaten shows the game's completed state (its tick), from our own save, which
  keeps it across events (Profile::boss_tiers).

## Co-op

## Co-op rejoining (2026-11-28)

- As the game, a co-op player whose connection drops or whose game closes can rejoin the running
  match; the home screen asks "Connection lost. Rejoin your co-op game?". Unlike the game, answering
  No doesn't lose it: the Co-op screen shows a Rejoin Co-op card while that match can be rejoined.
- The reconnecting, rejoining and "has rejoined the game" messages show in the in-game helper message
  rather than the game's popups.
- When the player who created the match leaves or crashes, the match goes on as in the game, but
  with a few seconds' pause while another player takes over hosting it (the game's matches run on
  NK's servers instead).
- Room codes are 8 characters (the game's are 6) from our own room code service.
  The lobby's button copies a rusttd6.com/join link that opens the game into the room (its embed: "Join my game on RustTD6!"). Opened
  while playing, the game pauses and asks whether to join (a co-op match left that way can be
  rejoined later).
- A co-op lobby player's info opens their profile screen, as in the game. It shows the public
  profile they share with the room (name, artwork, rank, medals, top towers and heroes, Named
  Monkeys and the stats they chose to share). The profile has no Follow, Add Friend or Team
  buttons, because RustTD6 has no NK accounts.

- The editor's own Add Mods row (58.0's, above the modifiers; before 58.0 the modifiers' row
  again under them, "Mods Included: ...") picks the match's mods, in place of picking them on the
  Mods page. Its strip shows each mod added as the game's mod cell (the mod's icon over its name,
  the cell's remove button; not the game's creation thumbnail and author bar). Add / Edit open the
  modifiers screen again with the host's mods (the Mods page's list: RustTD6 mods and BTD6 Mod
  Editor imports, each with its icon; the imports RustTD6 can't convert yet greyed out, saying
  why) in its Excluded / Included grids, a click moving one across, Remove All emptying Included,
  and the info panel naming the mod under the pointer with its description. Mods start off; a
  guest sees only the room's. On Done the mods are checked as a room takes them (a mod that can't
  be shared says why and the room keeps its mods) and every player gets them as before. A mod's
  own game mode is Standard's: Custom Rules hide them (setting rules goes back to the plain mode).
  Room mods apply on top of the Custom rules. When a mod added to the match makes round sets
  (a BTD6 Mod Editor import like HGV), a "Rounds: ..." button appears beside the special
  condition and cycles the mode's own rounds and each such set; the real editor has no round
  set screen we've read, so this button is ours.

- A co-op match is Standard (the difficulty and mode) unless the host sets Custom Rules. The
  lobby's Mods button (the boss button's place) opens the game's own Challenge Editor for the host
  (every other player sees it view only); it has no game type list (the banner under the map's
  name isn't a dropdown, as in the game with one game type). Rules left at the editor's defaults
  are Standard; anything else makes the match Custom: start cash, lives, max lives, start and end
  round, least cash / least tiers, the seven sliders, the modifiers, the towers available with
  their counts and path limits, max towers (the map, difficulty and mode stay the lobby's). They
  apply as the game applies a challenge (game/challenge.rs). The banner says what the match is:
  Standard or Custom Rules, with "+ N Mods" when it has mods. The editor (titled Custom Rules) has
  no map select, name, Random or Undo; its rules are centred in the map select's place, Play is
  Done (beside Reset, which also removes the mods), empty fields read Default, the lobby's
  difficulty and mode are shown without dropdown arrows, the Monkeys Available strip shows the
  towers allowed, it scrolls with the mouse wheel, and the lobby's Back / Change Hero buttons are
  hidden while it is open. The editor's Restrict button (or shift-clicking an included tower)
  opens the path limits, with the available towers (no heroes) listed on the left and each tier's
  circle labelled Tier 1 to 5 (the upgrades' own icons and names aren't shown).

## Settings: Map Decorations

## Map Decorations setting (2026-12-18)

- Settings > Visuals > Map Decorations: Auto (calendar, the default), Off, Halloween, Christmas,
  Easter, Fireworks / New Year, 4th of July or Bastille Day. BTD6 shows these only while NinjaKiwi
  runs that event (MapLoader.CheckAndLoadHolidaySkins with the server's active skin); here the
  player picks one, or Auto picks one by the computer's local date (advanced.rs calendar_event):
  Halloween 19 Oct - 2 Nov, Christmas 15 Dec - 5 Jan, Easter from 13 days before Easter Sunday to
  the day after, 4th of July 1 - 7 July, Bastille Day 8 - 15 July. The windows follow past events,
  not NinjaKiwi's schedule: Halloween 2025 ran 19 Oct - 2 Nov and Easter 2025 7 - 21 April
  (https://www.bloonswiki.com/Collection_Event_(BTD6)), the 2026 holiday event 23 Dec - 12 Jan
  (https://bloon.games/btd6-events/btd6-collection-event/), the Fireworks one "early-mid July".
  BTD6 has no New Year skin; the Fireworks, FourthOfJuly and BastilleDay skins look the same on
  maps and the home island except the event monkey. The first version's saved None becomes Auto.
- The chosen event's objects show the way the game's EnableEventObjects / DisableEventObjects /
  SwapEventObject / SwapEventTexture scripts set them on every map and on the home island
  (the night sky and backdrop for Fireworks, Halloween and Christmas island textures, event
  windmill, trees, fountain and pop-ups, snowfall and firework bursts). Not shown: the map event
  objects' particles (Monkey Meadow's confetti), a clicked windmill's speed-up (SpeedUpSlowDownRotation,
  base and event windmills alike) and the removed objects' event versions
  (daily chest, event monkeys, gift box), and Easter's nest that sits under the daily chest. The Christmas Boomerang (in the snowy pine left of the hut) stays out of sight until the tree is clicked (the game's scene shows its boomerang sticking out at rest; the owner's choice). Display only and per player: nothing goes over the
  network or into the simulation, so co-op players may each pick a different one.
