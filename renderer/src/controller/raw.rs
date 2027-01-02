//! What takes a click without being a button in the game's own files: many screens look for the click themselves
//! (`n.rect(path)` holds the pointer) on nodes they have made. A node drawn with one of these names is somewhere the
//! hand can go. The test below reads every such place in the source, so a new one is either here or explained there.
use std::collections::HashSet;
use std::sync::LazyLock;

/// ("#": a number, as in Mod12.)
const NAMES: &str = "
    Action AddAllBtn AddBtn AddButton AddCode AddListed AddMonkeyButton AddRestrictionsButton AllModsToggle ApplyAllButton Avatars
    Back BackButton BannerSettingsBtn Banners BaseTowerButton BossCheck BossDropdown Browse CamoToggle Cancel CancelButton Card# Cat# CatalogAction
    ChallengesTog Choice# Clear ClearBtn CloseBtn CloseSlotBtn Code CodeInput CollectionViewToggle Confirm ConfirmButton
    ContentBrowserTab ContinueBtn ContinueCard ContinueChallenge ContinueToggle Cosmetic# CosmeticCustom CreateBtn CreateModBtn Custom CustomMapBtn DefaultBtn
    Delete DeleteBtn DifficultyDropdown DoneDescriptionIcon Draft# E# EditBtn EditButton EditDownBtn EditMod EditModNameIcon EditNameBtn
    EditParameterBtn EditUpBtn EliteCheck EnableCheck EndRoundInput F# FavouriteCheck FavouriteToggle Favourites FlavorDropdown G#
    GalleryNext GalleryPrev GameModeDropdown Gear Hero# HomeButton I# InfoBtn Input InputField InstaTowerMenuBtn InventoryTab L# LeftBtn LibraryTab
    LikeToggle LinkBtn LinkTypeBtn Lst# M# MKToggle Manager MapMask MapsTog MaxLivesInput MaxTowersInput Minus MinusBtn Mod#
    ModDescription ModEnabledToggle ModInfoIcon ModListBtn ModNameInput ModOPBtn ModsTog MoreCell MoveDown MoveDownButton MoveUp MoveUpButton
    NameField New NewCellBtn NextPageBtn NextTrack NotificationPip OKButton OdysseysTog OkButton OpenFolderBtn OpenSlotBtn Option# P#
    ParagonButton ParameterAmount Pip# PlayBtn PlayButton PlayChallenge Plus PlusBtn Power# PowersTitle PowersToggle PresetsBtn
    PresetsSaveBtn PreviewContentBtn PreviousPageBtn PreviousTrack PublicSwapButton R# RailBloonBtn RailKnowledgeBtn RailMonkeyBtn
    RailPowerBtn RailRoundBtn RandomToggle RefreshBtn RegenToggle RemoveAllBtn RemoveBtn RemoveButton RemoveCommunity Rename ResetAllButton
    ResetBtn ResetButton ResetSettings RightBtn RoundSetDropdown RoundsetDropdown Row# RustTD# Save SaveButton Search SearchBar SearchField
    SelectTrackButton SellingToggle SettingsBtn ShowMore Skin# SocialShareBtn SortNewest SortPlayed SortPopular
    SpecialConditionInput SpecialConditionsDropdown StartRoundInput StartingCashInput StartingLivesInput Sub# SwitchVisualButton
    T# Tab# Tile# Toggle TrackIcon Trophy# TrophyStoreTab U# UpdateButton UpgradeButton UseMine V#";

static SET: LazyLock<HashSet<&str>> = LazyLock::new(|| NAMES.split_whitespace().collect());

/// Whether a node of this name takes clicks though it isn't a button.
pub fn takes_clicks(name: &str) -> bool {
    let stem = name.trim_end_matches(|c: char| c.is_ascii_digit());
    if stem.len() == name.len() { return SET.contains(name); }
    let mut key = String::with_capacity(stem.len() + 1);
    key.push_str(stem);
    key.push('#');
    SET.contains(key.as_str())
}

/// Names that take clicks where they stand alone, and are only a picture where they lie on a button: a map's picture, a
/// NEW ribbon, a map's Monkey Teams, the plus of an Add button, a shared card's upvotes and trophy (nothing to press), a song's note.
pub fn picture_on_a_button(name: &str) -> bool {
    matches!(name, "MapMask" | "New" | "Plus" | "LikeToggle" | "TrophyImgTgl" | "TrackIcon" | "SelectTrackButton" | "BtnOnject") || name.strip_prefix("Card").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Names that are a picture with no button under them too, if they're small: the note of the song that plays, the team
/// badges after a game. (New is the Challenge Editor's own button, Plus the one beside Minus.)
pub fn picture_by_itself(name: &str) -> bool { name == "TrackIcon" || name.starts_with("Card") && picture_on_a_button(name) }

#[cfg(test)]
mod tests {
    use super::*;

    /// Paths that stand there as something other than a name in quotes: the names they come to, or none where it's no
    /// place to go to (lists and panels, where a click beside them closes them; a closure's own argument; no node at all).
    /// "=": the game's own files have it as a button, toggle, dropdown or slider, which the hand finds by itself. That was
    /// not checked here: those files aren't in the repository.
    const SAME: [(&str, &str, &str); 116] = [
        // (A scrolling list's visible part: its rows are the buttons.)
        ("list_scroll.rs", "l.view", ""),
        ("map_clicks.rs", "p", ""),
        ("map_clicks.rs", "p: [f32; 2]", ""),
        ("boss_screen.rs", "{p}", ""),
        ("challenge_editor.rs", "Content", ""),
        ("challenge_editor.rs", "ExcludedBg", ""),
        ("challenge_editor.rs", "IncludedBg", ""),
        ("challenge_editor.rs", "MaxMonkeysBanner", ""),
        ("challenge_editor.rs", "Path {}", "UpgradeButton"),
        ("challenge_editor.rs", "{}", "="),
        ("challenge_editor.rs", "{MARKER_ICON}", "ModInfoIcon"),
        ("challenge_editor.rs", "Paths", ""),
        ("challenge_editor.rs", "SPECIAL_INPUT", "SpecialConditionInput"),
        ("challenge_editor.rs", "ScrollRect", ""),
        ("challenge_editor.rs", "Slider", "="),
        ("challenge_editor.rs", "base", ""),
        ("challenge_editor.rs", "p", ""),
        ("challenge_editor.rs", "part)", "Row0 Delete Save NameField"),
        ("challenge_editor.rs", "s", "="),
        ("challenge_editor.rs", "view", ""),
        ("challenge_editor.rs", "{CUSTOM_MAP_BTN}", "CustomMapBtn"),
        ("challenge_editor.rs", "{PRESETS_BTN}", "PresetsBtn"),
        ("challenge_editor.rs", "{PRESETS_SAVE_BTN}", "PresetsSaveBtn"),
        ("challenge_editor.rs", "{}", "DifficultyDropdown GameModeDropdown"),
        ("challenge_editor.rs", "{b}", "Minus Plus"),
        ("challenge_editor.rs", "{m}", "MKToggle SellingToggle CamoToggle ContinueToggle RegenToggle PowersToggle"),
        ("challenge_editor.rs", "{p}", "StartingCashInput StartingLivesInput MaxLivesInput StartRoundInput EndRoundInput"),
        ("controller_hud.rs", "Button", ""),
        ("coop_hud.rs", "Button", ""),
        ("coop_hud.rs", "GROUP", ""),
        ("coop_menu.rs", "LoadingObject", "="),
        ("coop_menu.rs", "MODS_BUTTON", "="),
        ("coop_menu.rs", "Option{i}", "="),
        ("coop_menu.rs", "drop_path(i)", "="),
        ("coop_menu.rs", "p", ""),
        ("coop_menu.rs", "{name}", "LeftBtn RightBtn"),
        ("corvus_spellbook.rs", "ROOT", ""),
        ("frontend.rs", "Option{k}", "="),
        ("frontend.rs", "card", "="),
        ("frontend.rs", "p", "Hero0"),
        ("frontend.rs", "path", "Skin0"),
        ("frontend.rs", "row", ""),
        ("game.rs", "i", ""),
        ("game.rs", "j", ""),
        ("game.rs", "mut g", ""),
        ("geraldo_shop.rs", "ROOT", ""),
        ("hud.rs", "PauseButton", ""),
        ("hud.rs", "PreviousUpgrade", ""),
        // (A panel that takes the clicks on the list under it; its button is ReviewMapBtn.)
        ("hud.rs", "ReviewMapReturn", ""),
        ("hud.rs", "{g}", ""),
        ("hero_in_game.rs", "card", "="),
        // (Buttons in the game's files; the panel is only where a click doesn't close it.)
        ("hub_info.rs", "ArrowNext", ""),
        ("hub_info.rs", "ArrowPrev", ""),
        ("hub_info.rs", "Panel", ""),
        ("hub_info.rs", "path", ""),
        ("insta_collection.rs", "Button", "="),
        ("insta_collection.rs", "p", ""),
        ("insta_collection.rs", "toggle", "CollectionViewToggle"),
        ("jukebox.rs", "FOLDER_BTN", "OpenFolderBtn"),
        ("jukebox.rs", "Icon", "EditUpBtn EditDownBtn"),
        ("jukebox.rs", "{p}", ""),
        ("map_logic.rs", "t", ""),
        ("menu_pages.rs", "InfoButton", "="),
        ("menu_pages.rs", "JOIN_INPUT", "CodeInput"),
        ("menu_pages.rs", "KNOWLEDGE_PANEL", ""),
        ("menu_pages.rs", "Panel", ""),
        ("menu_pages.rs", "TROPHY_RANDOM", "RandomToggle"),
        ("menu_pages.rs", "button", "AddButton"),
        ("menu_pages.rs", "p", "="),
        // (Powers, checked: a Button, and ten Toggles in the popup it opens.)
        ("menu_pages.rs", "ProUpgradesButton", "="),
        ("menu_pages.rs", "pro_toggle(c)", "="),
        ("menu_pages.rs", "path", "="),
        ("menu_pages.rs", "tick", "EnableCheck"),
        ("menu_pages.rs", "{name}", "="),
        ("menus.rs", "Bg", ""),
        ("menus.rs", "sl", "="),
        ("mod_browser.rs", "BG", ""),
        ("mod_browser.rs", "Background", ""),
        ("mod_browser.rs", "Close", ""),
        ("mod_browser.rs", "Playlist", ""), // (A mod's details over the Mod Manager: a click beside them closes them.)
        ("mod_browser.rs", "Content", ""),
        ("mod_browser.rs", "card", "Card0"),
        ("mod_browser.rs", "path", ""),
        ("mod_browser.rs", "row", "="),
        ("mod_browser.rs", "super::hub_info::BUTTON", "="),
        ("mod_browser.rs", "{action}", "Minus Plus"),
        ("mod_browser.rs", "{btn}", "PreviousPageBtn NextPageBtn"),
        ("mod_browser.rs", "{name}", "MoveUpButton MoveDownButton"),
        ("mod_browser.rs", "{row}", "="),
        ("mod_browser.rs", "{tab}", "ContentBrowserTab LibraryTab ChallengesTog MapsTog ModsTog"),
        ("mod_editor.rs", "LinkTypeGroup", ""),
        ("mod_editor.rs", "ModContent", ""),
        ("mod_editor.rs", "PARAM", ""),
        ("mod_editor.rs", "Panel", ""),
        ("mod_editor.rs", "SIDE", ""),
        ("mod_editor.rs", "Viewport", ""),
        ("mod_editor.rs", "p", ""),
        ("mod_editor.rs", "path", "G0"),
        ("mod_editor.rs", "row", "L0"),
        ("mod_editor.rs", "{node}", "RailRoundBtn RailMonkeyBtn RailBloonBtn RailKnowledgeBtn RailPowerBtn"),
        ("mod_editor.rs", "{p}", ""),
        ("mod_tiers.rs", "list[i]", ""),
        ("placement_buttons.rs", "PATHS[i]", ""),
        ("placement_buttons.rs", "path", ""),
        ("powers_menu.rs", "SHOW_INSTAS", ""),
        ("powers_menu.rs", "Scroll", ""),
        ("powers_menu.rs", "UI", ""),
        ("powers_menu.rs", "view", ""),
        ("profile_browser.rs", "DROPDOWN", "="),
        ("profile_browser.rs", "Option{i}", "="),
        ("profile_browser.rs", "path", ""),
        ("profile_browser.rs", "{CUSTOM_CARD}", "CosmeticCustom"),
        ("profile_browser.rs", "{name}", "Avatars Banners"),
        ("profile_browser.rs", "{}", "="),
        ("removable_panel.rs", "PANEL", ""),
        ("sandbox.rs", "n", ""),
    ];

    /// Every place in `text` that looks for the pointer in a node: the line, and the path or the name that stands for it.
    fn looks(text: &str) -> Vec<(usize, String)> {
        let mut out = Vec::new();
        for (what, needs_contains) in [("hit(", false), (".rect(", true)] {
            for (at, _) in text.match_indices(what) {
                if !needs_contains && text[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.') { continue; }
                let from = at + what.len();
                let mut depth = 1;
                let Some(len) = text[from..].char_indices().find(|(_, c)| { depth += match c { '(' => 1, ')' => -1, _ => 0 }; depth == 0 }).map(|(i, _)| i) else { continue };
                let (args, after) = (&text[from..from + len], &text[from + len..]);
                let near: String = after.chars().take(60).collect();
                if needs_contains && !near.split(';').next().unwrap_or("").contains("contains(") { continue; }
                let path = match args.split('"').nth(1) { Some(path) => path.rsplit('/').next().unwrap_or(path).to_owned(), None => args.rsplit(',').next().unwrap_or(args).trim().trim_start_matches('&').to_owned() };
                out.push((text[..at].matches('\n').count() + 1, path));
            }
        }
        out
    }

    #[test]
    fn whatever_takes_a_click_can_be_reached() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let (mut missing, mut found) = (Vec::new(), 0);
        // (game.rs is the simulation: it has no buttons, and its own closures named `hit`.)
        for file in std::fs::read_dir(dir).unwrap().flatten().filter(|f| f.path().extension().is_some_and(|e| e == "rs") && f.file_name() != "game.rs") {
            let name = file.file_name().to_string_lossy().into_owned();
            let text = std::fs::read_to_string(file.path()).unwrap();
            let text = text.split("#[cfg(test)]\nmod tests").next().unwrap();
            for (line, path) in looks(text) {
                found += 1;
                // ("Mod{i}" is Mod0 and so on.)
                let node = path.split('{').next().unwrap().to_owned() + if path.contains('{') { "0" } else { "" };
                if takes_clicks(&node) { continue; }
                let known = SAME.iter().find(|s| s.0 == name && s.1 == path).map(|s| s.2);
                if !known.is_some_and(|names| names == "=" || names.split(' ').filter(|n| !n.is_empty()).all(takes_clicks)) { missing.push(format!("(\"{name}\", \"{path}\"), // {line}")); }
            }
        }
        missing.sort();
        assert!(missing.is_empty(), "a click is looked for here, and a controller's hand doesn't know: add the node's name to NAMES, or say in SAME what it is\n{}", missing.join("\n"));
        assert!(found > 200, "the search still finds them: {found}");
    }
}
