"""The table of every button (docs/dev/research/buttons.md): BTD6's, by screen, with what it calls, beside ours and how it was checked.

    python tools/ui/button_table.py <button_calls.py's json> <out.md> <presses.txt> [<presses.txt> ...]

Checked "pressed": tools/ui/press_all.py pressed it and the screen changed or a sound played. "read": the code names it. A button of a feature
RustTD6 leaves out (docs/DEVIATIONS.md) isn't listed; such screens are named at the end. Ours that BTD6 hasn't are listed too.
"""
import collections
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# BTD6's screen -> ours (press_all.py's names; none: only reached another way).
SCREENS = {
    "MainMenuUi": ["main"], "SettingsUI": ["settings"], "AccessibilitySettingsUI": ["advanced"], "HotkeysUI": ["hotkeys"], "ExtraSettingsUI": ["extras"],
    "LanguageSelectUI": ["language"], "MapSelectUI": ["maps", "custommaps"], "HeroDetailsUI": ["heroes"], "MonkeySelectUI": ["monkeys"],
    "DifficultySelectUI": ["difficulty"], "ModeSelectUI": ["modes", "modes_hard"], "KnowledgeMainUI": ["knowledge"], "KnowledgeSkillTreeUI": ["knowledge_tree"],
    "PowersSelectUI": ["powers"], "StoreUI": ["store"], "TrophyStoreUI": ["trophy_store"], "PlayerStatsUI": ["profile"], "JukeboxUI": ["jukebox"],
    "MailboxUI": ["mailbox"], "BossEventUI": ["boss_event"], "BossEventPlayUI": ["boss_play"], "ChallengeRulesUI": ["boss_rules", "boss_elite_rules"],
    "ChallengeEditor": ["custommatch"], "CoopJoinMatchUI": ["join_match"], "PlaySocialUI": ["social"], "CoopLobbyUI": ["coop_lobby"],
    "ContentBrowserUI": ["content", "mods"], "CreatorHubUI": ["creator"], "TowerUpgradesUI": ["g_upgrades"], "HeroInGameUI": ["g_hero_levels"],
    "PauseScreenUI": ["g_pause"], "InGameUi": ["g_hud", "g_tower", "g_hero", "g_sandbox"], "VictoryUI": ["g_victory"], "DefeatUI": ["g_defeat"],
    "CoopVictoryUI": [], "CoopDefeatUI": [], "BossVictoryUI": [], "BossDefeatUI": [], "BossCoopVictoryUI": [], "InstaTowerUI": [], "LevelUpUI": [],
    "CommonForegroundUI": [],
}
# Why a button of the game isn't in ours, or stands there under another name: the first that fits its place, name and handler.
WHY = [
    (r"JewelBar|JewelButton|[Gg]amepad|FakeBtn|FakeButton|FakeToggle|(Prev|Next)(Sub)?TabBtn|FocusButton", "gamepad prompt: ours has its own controller keys (controller.rs)"),
    (r"Rogue|Frontier|Artifact|Sheriff|Legend|Odyssey|Campfire", "left out: Legends and Odysseys"),
    (r"Iap|[Ss]tore[Bb]undle|BuyHero|BuyButton|buyHero|RestoreButton|InstaStore|BuyInsta|Purchase|Bundle|webstore|WebStore|StarterPack", "left out: nothing to buy, all is unlocked"),
    (r"PowerPro|powerPro|path\dUpgradeButtons|baseUpgrade", "left out: Power Pros"),
    (r"Teams|Clan|Guild|SweepStakes|CollectionEvent|GoldenBloon|SocialSeason|Season|Perks|BossRush|Race|Contested|Sweepstake|DailyReward|Quest|Leaderboard", "left out: events, seasons, teams, leaderboards (DEVIATIONS)"),
    (r"XBox|Xbox|Twitch|Apple|Google|PlayStation|Achievement|AccountLink|LinkAccount|Friend|Invite|OnlineStatus|Analytics|DataConsent|Accolade|Nexus|Privacy", "left out: online account and platform services"),
    (r"LetterTemplate", "left out: the Mailbox is empty, no server mail (DEVIATIONS)"),
    (r"ScreenSize|60fps", "later: the owner put the display picker after 1.0"),
    (r"Cursor", "ours: the cursor size slider (DEVIATIONS)"),
    (r"Debug|DELETE|Future Update|_OLD|Temp\b", "not shown in the game either"),
    (r"ControlPadPlayerMenu|ScrollButtons|TextFloat|Content/Heading", "couch co-op's controller menu (ours: coop_hud.rs, one player a computer)"),
    (r"AdvancedSearchPanel|AuthorGroup|TimeToggleGroup|ModContent|Mods/(All|Has|No)|VerticalLayoutGroup/", "left out: the advanced search (DEVIATIONS)"),
    (r"GameHints", "left out: the hints toggle (DEVIATIONS)"),
    (r"DisableNudge", "not offered on a computer in the game either (touch and controller only)"),
    (r"RetryForMM|GiftboxButton|HeroBooster", "left out: nothing to buy, all is unlocked"),
    (r"CreateMatch", "read, as CreateMatch"),
    (r"CoopLocalGamePanel", "open: a row for a local game on the join screen, not looked into; ours has none"),
    (r"CouchCoop", "left out: several players on one computer"),
    (r"BossEventCard|CoopCard|TeamInfo", "left out: events and teams"),
    (r"BossMatchUI|PublicButton", "ours: a boss row of its own; no public matches (DEVIATIONS)"),
    (r"LocalRefreshButton", "hidden in the game's scene"),
    (r"ResetMap|SaveMap", "left out: the map editor"),
    (r"HubRoot/Rail", "read, as HUB_ROWS (mod_browser.rs)"),
    (r"LibraryRoot|ModEditor|ModGameAsset", "left out: the Creator Hub's library, NK's editor (DEVIATIONS)"),
    (r"CoopPlayersInfo|ScrollingObject", "no script of the game uses it"),
    (r"Paths/Buttons", "hidden in the game's scene: Apply All and Reset All stand there"),
    (r"AddMonkeyButton", "read, as AddMonkeyButton"),
    (r"SelectHero/Heroes|CustomMapTile", "a row the game copies: ours copies it under a name of its own"),
    (r"LevelUpScreen", "read (level_up.rs: a click anywhere goes on)"),
    (r"Prefab|/Content/|Item\b|Item \(|Template", "a row the game copies: ours copies it under a name of its own"),
]


def why(*of):
    text = " ".join(of)
    return next((w for rx, w in WHY if re.search(rx, text)), None)


# A press that changed nothing, and why that is right (looked at one by one).
SILENT = [
    (r"FakeToggle|TabBtn|ToggleContext|ScrollingObject", "gamepad prompt"),
    (r"^(Featured|TrophyStoreTab|Normal|Primary|Section0|Skin0|UpgradePanel|Hero3|DefaultTexture|B0)$", "already chosen"),
    (r"^(FastTrackMode|DoubleCashMode|Mods|Toggle)$", "only its tick changes: seen in the picture"),
    (r"^CodeInput$", "waits for typing"), (r"^RestoreBtn$", "nothing to restore"),
    (r"^StatCategoryDropdown$", "one category left (DEVIATIONS)"), (r"^EventButton$", "no boss event was on"),
]


def silent(name):
    return next((f" ({w})" for rx, w in SILENT if re.search(rx, name)), "")


def pressed(files):
    """our screen -> button -> [(x, y), changed %, new lines]"""
    out = collections.defaultdict(lambda: collections.defaultdict(list))
    for f in files:
        for line in Path(f).read_text(encoding="utf8", errors="replace").splitlines():
            screen, name, at, share, new = (line.split(" | ", 4) + [""])[:5]
            out[screen][name].append((at, float(share), new.strip()))
    return out


def does(calls, fields):
    told = [f"{t.split('.')[-1]}.{m}" + (f"({a})" if a else "") for t, m, a in calls if "Sound" not in m]
    return ", ".join(dict.fromkeys(told)) or ", ".join(dict.fromkeys(f for f in fields if not f.startswith("Jewel."))) or "-"


def main(calls, out, *files):
    game = json.loads(Path(calls).read_text(encoding="utf8"))
    ours = "\n".join(p.read_text(encoding="utf8", errors="replace") for p in (ROOT / "renderer/src").glob("*.rs"))
    runs = pressed(files)
    text, count = [], collections.Counter()
    for scene, pages in SCREENS.items():
        rows, seen = [], collections.OrderedDict()
        for s in (scene, scene + " (shared)"):
            for path, _, call, fields in game.get(s, []):
                parts = path.split("/")
                seen.setdefault((parts[-1], does(call, fields)), []).append("/".join(parts[-3:-1]))
        done = {k: v for p in pages for k, v in runs.get(p, {}).items()}
        for (name, what), where in seen.items():
            hit = [r for p in pages for r in runs.get(p, {}).get(name, [])]
            base = re.escape(re.sub(r"[ _]?\(?\d+\)?$", "", name))
            named = re.search(rf'["/]{re.escape(name)}["/]', ours) or (re.search(rf'["/]{base}[ _]?\(?\{{', ours) if base else None)
            reason = why(where[0], name, what)
            twins = len({w for n, w in seen if n == name})
            if twins > 1:
                # Several of the game's buttons have this name, and a press only knows the name: which of ours it was can't be told,
                # so the one asked about has to stand in our code by its place, and the presses are given for the name.
                place = [p for p in where[0].split("/") if p not in ("Canvas", "Container", "Panel", "Buttons", "Group")]
                stands = any(re.search(rf'["/]{re.escape(p)}["/]', ours) for p in place) or "/{name}Btn" in ours and any(re.search(rf'"{p[:-3]}"', ours) for p in place if p.endswith("Btn"))
                live = [r for r in hit if r[1] >= 0.02 or r[2]]
                kind = "reason" if reason else "read" if stands else "none"
                how = reason or (("read" if stands else "**not found**") + (f"; {len(live)} of our {len(hit)} of this name answer" if hit else ""))
                count[kind] += 1
            elif hit:
                live = [r for r in hit if r[1] >= 0.02 or r[2]]
                how = f"pressed: {len(live)} of {len(hit)} answer" + ("" if live else silent(name))
                count["pressed" if live else "silent"] += 1
            elif named:
                how = "read"
                count["read"] += 1
            elif reason:
                how = reason
                count["reason"] += 1
            else:
                how = "**not found**"
                count["none"] += 1
            rows.append(f"| {name} | {where[0]}{f' (+{len(where) - 1})' if len(where) > 1 else ''} | {what} | {how} |")
        names = {n for n, _ in seen}
        for name, hits in done.items():
            if name not in names:
                live = [r for r in hits if r[1] >= 0.02 or r[2]]
                rows.append(f"| {name} | ours: {', '.join(pages)} | - | pressed: {len(live)} of {len(hits)} answer{'' if live else silent(name)} |")
                count["pressed" if live else "silent"] += 1
        text += [f"## {scene}" + (f" ({', '.join(pages)})" if pages else ""), "", "| Button | Where | What the game does | Ours, checked how |", "|---|---|---|---|", *rows, ""]
    left = sorted({s.removesuffix(" (shared)") for s in game} - set(SCREENS))
    head = ["# Every button of BTD6 58.2's screens, beside ours", "",
            "Written by `tools/ui/button_table.py` from `button_calls.py` (the game's scenes) and `press_all.py` (each of our buttons pressed in a run of its own).",
            f"{count['pressed']} pressed and answering, {count['silent']} pressed without an answer, {count['read']} read in the code, {count['reason']} not in ours for the reason given, {count['none']} not found in ours.", ""]
    Path(out).write_text("\n".join(head + text + ["## Screens left out", "", "Features RustTD6 doesn't have (docs/DEVIATIONS.md), cutscenes and platform screens: " + ", ".join(left) + "."]) + "\n", encoding="utf8")
    print(dict(count), len(left), "screens left out")


if __name__ == "__main__":
    main(*sys.argv[1:])
