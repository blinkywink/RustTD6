"""The owner's own features (docs/DEVIATIONS.md) that BTD6 doesn't have: a pass that makes a screen like the
original must not take them out. On 2026-12-23 one removed the cursor size slider as "not in the game".

If this fails, put the feature back. Take a line out of FEATURES only when the owner said to remove it; add one for
each new feature of ours."""
import unittest
from pathlib import Path

SRC = Path(__file__).resolve().parents[2] / "renderer" / "src"
# text in the client's source -> what it is
FEATURES = {
    "Show Performance Stats": "performance panel in a match",
    "Scroll Maps with Mouse Wheel": "wheel turns the map pages",
    "Mute in Background": "silence while unfocused",
    "Pause When Unfocused": "pause menu when the window loses focus",
    "Show Hotkeys On Shop": "keys on the shop's tiles",
    "Hide Boss Button": "main menu without the boss button",
    "Skip Startup Screen": "straight to the title screen",
    "Window Size": "window presets",
    "Limit FPS In Background": "30 FPS behind other windows",
    "Render Scale": "render scale slider",
    "FPS Limit": "frame limit slider",
    "Show Mods Button": "Mods button on the main menu",
    "Mod Manager": "mod manager",
    "fn refresh_browser": "mod browser: the Content Browser's Mods tab (the old page's Browse Mods, owner 2026-12-23)",
    "Cursor Speed": "controller cursor speed",
    "Bloon Size": "bloon size option",
    "Monkey Size": "monkey size option",
    "Boss Size": "boss size option",
    "BossDropdown": "boss row in the custom match rules",
    "btd6store.ninjakiwi.com": "support-Ninja-Kiwi popup in place of the store",
    "advanced-icon": "our logo on the Advanced Options button",
    "CursorSlider": "cursor size slider on the Hotkeys screen, beside the game's three cursor sizes",
    "let challenge=bosses.and_then(|b|template(": "Boss button in the main menu's event slot (Boss Challenge without a live event)",
    "{SOCIAL_BUTTONS}/BossMatch": "Boss card on the Play Social screen (Quick Match's slot)",
    "fn catalog_list_all": "RustTD6 Mods tab in the Content Browser (our catalogue, in place of Odysseys)",
    "Open Mods Folder": "Mod Manager button that opens the mods folder",
    "Reload Mods": "Mod Manager button that rescans the mods folder",
    "covered(BUTTON)": "co-op button and panel slide away under the upgrade panel",
    "Play this round again with all your lives?": "free Continue's own popup text",
    "WideView": "wheel zoom and right / middle drag on a mod's larger map",
    "const CB_SCALE:f32=0.9": "Content Browser cards at 0.9, two rows without scrolling",
    "fn show_mm_details": "a mod's gear in the Mod Manager: its settings, updates and Remove",
    "Discord status": "Discord Rich Presence and its setting (not on iOS)",
}


class CustomFeatureTests(unittest.TestCase):
    def test_every_feature_of_ours_is_still_in_the_client(self):
        code = "\n".join(p.read_text(encoding="utf-8") for p in SRC.rglob("*.rs")).lower()
        gone = [f"{k} ({v})" for k, v in FEATURES.items() if k.lower() not in code]
        self.assertEqual(gone, [], "features of ours that are gone; put them back (see the top of this file)")


if __name__ == "__main__":
    unittest.main()
