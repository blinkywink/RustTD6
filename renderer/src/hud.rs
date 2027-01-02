//! The in-game HUD built from the game's own UI prefabs (tools/assets/dump_ui_prefab.py):
//! MainHudLeftAlign (lives, cash), MainHudRightAlign (round), RightPanel (tower shop, Go /
//! fast forward) and TowerSelectionMenu + TSMThemeDefault (upgrades). Prefab objects that
//! only other game modes use are switched off here, as the game's scripts would.

use crate::game::{Game, TargetMode};
use crate::ui::{find_icon, icon_key, Fonts, Sprites, TextBox, TmpStyle};
use crate::uitree::{draw_tree, Ctx, Node, R};
use macroquad::prelude::*;
use std::collections::HashMap;
use std::path::Path;
#[path = "coop_hud.rs"]
mod coop_hud;
#[path = "boss_hud.rs"]
mod boss_hud;
pub(crate) use boss_hud::completion_time;
#[path = "placement_buttons.rs"]
mod placement_buttons;
#[path = "controller_hud.rs"]
mod controller_hud;
pub use placement_buttons::PlaceClick;

/// ShopMenu16:9 width (canvas units).
const SHOP_W: f32 = 600.0;

const SHOP: &str = "ShopMenu16:9";
/// The bottom-bar shop below 14:9 (render3d::layout bottom).
const SHOP_BOTTOM: &str = "ShopMenu4:3";
const TSM_OPTS: &str = "Ratio/Scaler/TowerElements/SelectedTowerOptions";
const THEMES: &str = "Ratio/Scaler/TowerElements/SelectedTowerInformation/TowerSelectionMenuThemes";

/// Localization key (English.xml `TT_*`) for a `TargetMode`.
fn target_mode_label(loc: &HashMap<String, String>, mode: TargetMode, air: bool) -> String {
    let key = match mode {
        TargetMode::First => "TT_First",
        TargetMode::Last => "TT_Last",
        TargetMode::Close => "TT_Close",
        TargetMode::Strong => "TT_Strong",
        TargetMode::Pointer if air => "TT_FollowTouch",
        TargetMode::Pointer => "TT_Normal",
        TargetMode::Point if air => "TT_LockInPlace",
        TargetMode::Point => "TT_Locked",
        TargetMode::Pursuit => "TT_Pursuit",
        TargetMode::Circle => "TT_Circle",
        TargetMode::FigureEight => "TT_FigureEight",
        TargetMode::Infinite => "TT_FigureInfinite",
        TargetMode::Centered => "TT_Centered",
        TargetMode::Wingmonkey => "TT_Wingmonkey",
        TargetMode::Track => "TT_Track",
        TargetMode::CloseTrack => "TT_CloseTrack",
        TargetMode::SmartTrack => "TT_SmartTrack",
        TargetMode::AutoTrack => "TT_AutoTrack",
        TargetMode::Submerge => "TT_Submerge",
        TargetMode::Elite => "TT_Elite",
        TargetMode::Independent => "TT_TargetIndependant",
        TargetMode::SniperParagon => "TT_SniperParagonElite",
        TargetMode::Patrol => "TT_PatrolPoints",
        TargetMode::DivideAndConquer => "TT_DivideAndConquer",
        TargetMode::ZoneDefense => "TT_ZoneDefense",
        TargetMode::AmbushPoints => "TT_AmbushPoints",
        TargetMode::NoAmbushPoints => "TT_NoAmbushPoints",
    };
    let fallback = if air { mode.air_label() } else { mode.label() };
    loc.get(key).cloned().unwrap_or_else(|| fallback.to_string())
}

/// The upgrade panel for TowerModel.towerSelectionMenuThemeId: TowerSelectionMenu loads that theme's
/// own prefab, with its own layout ("ActionButton" is TSMThemeWithActionButton).
/// Hides every pressable part of a tower menu theme but its own close, info and hero-levels buttons (both
/// only show text; the game's rule for the levels one is not read) and the named monkey banner, which
/// `can_edit` handles, noting what was hidden in `out`.
fn hide_owner_buttons(n: &mut Node, at: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
    for (i, c) in n.children.iter_mut().enumerate() {
        if !c.active || matches!(c.name.as_str(), "CloseButton" | "InfoToggleButton" | "UpgradeToggleButton" | "TSMNamedMonkeysInput") {
            continue;
        }
        at.push(i);
        if c.pressable() {
            c.active = false;
            out.push(at.clone());
        } else {
            hide_owner_buttons(c, at, out);
        }
        at.pop();
    }
}
fn show_again(n: &mut Node, hidden: &[Vec<usize>]) {
    for path in hidden {
        let mut c = Some(&mut *n);
        for &i in path { c = c.and_then(|c| c.children.get_mut(i)); }
        if let Some(c) = c { c.active = true; }
    }
}

fn theme_path(id: &str) -> String {
    let file = match id {
        "" => "Default",
        "ActionButton" => "WithActionButton",
        id => id,
    };
    format!("{THEMES}/TSMTheme{file}")
}

/// Themes whose TSMActionButton (a TSMWithActionButton) sets a point: shown while the tower has that
/// input (TSMThemeWithActionButton.UpdateActionButton, InGame.HasCustomInput).
const POINT_THEMES: [&str; 6] = ["TechBotPrime", "ActionButton", "MortarMonkey", "SelectPointInput", "TechBotAmbushTech", "TechBotAmbushNetwork"];
const INFO: &str = "Ratio/Scaler/InfoPanel";
/// TowerSelectionMenu.GetAdvancedStat's rows.
const ADV_STATS: usize = 7;

/// The tower panel's keys (TowerSelectionMenu.OnUpdate, InGame.CheckShortcutKeys).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TowerKey {
    Special,
    Special2,
    MergeBeast,
    CenteredPath,
}

/// The buttons a Tower Special key may press on this theme, in order: the first one showing is
/// pressed (the theme's GetButtonIDTowerSpecial / Special2; a Banana Farm presses Collect or
/// Deposit too).
pub fn special_buttons(theme: &str, second: bool) -> &'static [&'static str] {
    const CAMO: [&str; 2] = ["CamoTargetPriorityToggle", "ButtonGroup/CamoTargetPriorityToggle"];
    match (theme, second) {
        (t, false) if t.starts_with("AmmoSwap") || t.starts_with("Bloonscrapper") || t.starts_with("Sheriff") || t == "Camo" => &CAMO,
        ("AmbidextrousRangs", false) => &["LeftHandButton", "RightHandButton"],
        ("Rosalia", false) => &["ButtonGroup/LeftHandButton", "ButtonGroup/RightHandButton"],
        ("Rosalia", true) => &["ButtonGroup/JumpButton"],
        ("AmmoSwap", true) => &["AmmoSwapAbilityToggle"],
        ("BananaFarm" | "BananaFarmDeposit", false) => &["BankButtonGroup/BankCollect/BankCollectBtn"],
        ("BananaFarm" | "BananaFarmDeposit", true) => &["BankButtonGroup/BankDeposit/BankDepositBtn"],
        ("BloonscrapperDeposit", true) => &["BankDeposit/BankDepositBtn"],
        ("BananaFarmer", false) => &["ButtonLayout/TSMActionButton"],
        ("BeastHandler", false) => &["ButtonGroup/SelectPointButton", "ButtonGroup/MoveButtonSecond"],
        ("BeastHandler", true) => &["ButtonGroup/MoveButton"],
        ("Desperado", false) => &["CamoTargetPriorityToggle", "ButtonGroup/CamoTargetPriorityToggle", "BountyHunterToggle"],
        ("Desperado", true) => &["BountyHunterToggle"],
        ("MonkeyAce", false) => &["ButtonGroup/ReverseToggle"],
        ("MonkeySub", false) => &["SubmergeButton"],
        ("MermonkeyTrance" | "SelectPointOrDefault", false) => &["SelectTargetPosButton", "SelectDefaultButton"],
        ("UnpoppedArmy", true) => &["ButtonGroup/TSMActionButton"],
        ("ZephyrSense", false) => &["ShortStanceButton", "LongStanceButton"],
        ("ZephyrSense", true) => &CAMO,
        (t, false) if t.starts_with("TechBot") => &["AutoActivateButton", "ManualActivateButton"],
        (_, false) => &["TSMActionButton", "CamoTargetPriorityToggle", "ButtonGroup/CamoTargetPriorityToggle"],
        (_, true) => &[],
    }
}

pub enum Action {
    ModEvent(String,String),
    ModTowerEvent(String,String,u64),
    /// A Named Monkey renamed (key, name): already saved; co-op rooms hear of it.
    MonkeyName(String,String),
    ModDismiss,
    Coop(rrbtd6_coop::Action),
    /// A shop tower pressed: primed, in hand once the cursor is on the map (placing.rs).
    Prime(usize),
    /// The shop list moved (ShopMenu.MenuScrolled).
    ShopScrolled,
    Go,
    /// The hero panel's upgrades button: this hero's (Tower.id) level screen.
    HeroLevels(u64),
    /// Apopalypse's warning popup Play: start the rounds (UnityToSimulation.StartRound).
    StartRounds,
    /// Co-op load popup's OK: flash the green placement zone helper (PlaceTowerHere).
    CoopAreaHint,
    Upgrade(usize),
    Sell,
    SellRemoveable,
    /// RemovablePanel's Cancel: the removeable is deselected.
    CancelRemoveable,
    /// The selected map machine's button.
    /// The advanced stats' eye button: the panel shows Pops (true) or Damage (false); saved.
    ShowPops(bool),
    Target(TargetMode),
    /// "Set Target": the next click on the map sets the selected tower's aim point.
    SetPoint,
    /// A Beast Handler move button (leash slot): pick the pet's new point.
    MovePet(usize),
    /// An InfoPanel row's merge button (upgrade path): pick the Beast Handler to merge into.
    MergeBeast(usize),
    /// Back to the default target (Mermonkey's Select Default).
    DefaultPoint,
    Close,
    /// Gear button: the pause screen.
    Pause,
    /// Shop "Upgrades" button: the upgrade tree of this shop tower.
    Upgrades(usize),
    /// An ability button (by ability name).
    Ability(String),
    /// One tower's own ability button beside its panel (tower id, ability name).
    TowerAbility(u64, String),
    /// The sandbox bloon menu.
    Sandbox(crate::sandbox::SandboxAction),
    /// The temple popup's OK: buy (tower, path).
    TempleUpgrade(u64, usize),
    /// A Geraldo shop item picked: used now, or taken in hand for the next map click.
    GeraldoItem(usize),
    /// The spellbook's Cast / Dismiss on this spell (CorvusSpellType): UnityToSimulation's
    /// ActivateCorvusSpell (Recovery's Dismiss: EndCorvusRecovery).
    CorvusSpell(u8),
    /// A Power picked in the Powers menu (its id): taken in hand for the next map click.
    Power(String),
    /// An Insta Monkey taken from its menu: the tower and its tiers.
    Insta(usize, [u8; 3]),
    /// The camo priority toggle (TSMThemeCamo...): flip it on the selected tower.
    CamoPrio,
    /// The Desperado's bounty hunter toggle (TSMThemeDesperado): marked bloons first.
    MarkedPrio,
    /// AmbidextrousRangs: throw with the left (true) or right hand.
    Hand(bool),
    /// Rosalia's weapon: grenades (true) or the laser.
    SwapWeapon(bool),
    /// Rosalia's pursuit on or off.
    Pursuit(bool),
    /// Rosalia's Jump: pick the point.
    Jump,
    /// Sniper 0-4-0+: Supply Drop / Ammo Swap.
    ToggleAbility,
    /// The Recharge button (Super Monkey Beacon, Monkey Boost Pro, Energising Totem).
    Recharge,
    /// TSMThemeMonkeySub's submerge button: submerge / surface the selected Sub.
    Submerge,
    /// TSMThemeMonkeyAce's reverse button.
    Reverse,
    /// Skywarden: switch between Spread and Focus stance.
    Stance,
    /// TSMThemeSuperMonkey's left-hand target row: set the off hand's mode.
    LeftTarget(TargetMode),
    /// TSMThemeBananaFarm: collect this bank (false) or every bank (true).
    BankCollect(bool),
    /// Bank Deposits (Monkey Knowledge): cash into the selected bank.
    BankDeposit,
    /// Banana Farmer Pro: pick the Banana Farm to link.
    RegrowPick,
    /// Tech Bot Prime: manual (true) or automatic activation.
    TechManual(bool),
    /// TSMThemeSmallUpgradeable's button: the statue light's upgrade (Game::queued_themes).
    ThemeUpgrade,
    /// Review Map's return button (RightPanel ReviewMapReturn): back to the end screen.
    ReviewReturn,
}

pub struct Hud {
    /// Advanced > Show Hotkeys On Shop: the bound keys (action -> key) while it's on, else None.
    pub(crate) shop_keys: Option<std::collections::HashMap<String, crate::keybinds::Chord>>,
    pub(crate) mod_ui:crate::mod_ui::ModUi,
    pub(crate) account_ui:crate::account_ui::AccountUi,
    coop: coop_hud::CoopHud,
    boss: boss_hud::BossHud,
    place_btns: placement_buttons::PlaceButtons,
    pub(crate) left: Node,
    right: Node,
    shop: Node,
    /// Shop layout animations (`AbilityPanelFlip` / `BloonsPanelFlip`, paths relative to RightPanel).
    right_runtime: serde_json::Value,
    sandbox_flip: Option<(bool, f64)>,
    pub(crate) tsm: Node,
    /// The selected removeable's popup (RemovablePanel).
    pub(crate) removable_panel: crate::removable_panel::RemovablePanel,
    /// The removeable's (or map machine's) cost, whether the player can pay and its place on the ground, while one is selected.
    pub removeable: Option<(i32, bool, [f32; 2])>,
    /// The panel text's localisation key (Removeable.textKey, else "Removable Cost"), kept while
    /// the panel closes.
    pub removeable_text: String,
    /// A RoundRemoveable's rounds left, reward, and whether its removal runs.
    pub removeable_rounds: Option<(i32, i32, bool)>,
    /// The panel's text when a map machine was selected last (MapGizmoToSimulation.GetButtonText), kept while the panel closes.
    pub gizmo_text: Option<String>,
    /// The shop item or spell whose hotkey was pressed this frame ("Tower Panel Inventory", from 0).
    pub(crate) inventory_key: Option<usize>,
    pub(crate) sprites: Sprites,
    pub(crate) fonts: Fonts,
    /// icon_key(upgrade name) -> sprite name.
    pub(crate) icons: HashMap<String, String>,
    /// Ability ("...AA") icons by normalised ability / upgrade name.
    pub(crate) ability_icons: HashMap<String, String>,
    pub scale: f32,
    /// Shop button shown as selected (name box at the top of the shop).
    shop_sel: usize,
    /// The placed tower the shop last took its title from (its id).
    shop_from: Option<u64>,
    /// Shop list scroll, its press and its inertia (placing.rs).
    list: crate::placing::ShopList,
    /// The shop layout the scroll position belongs to (ShopMenu4:3 when true).
    shop_bottom: bool,
    shop_tap: ShopTap,
    /// TSM "i" button: the InfoPanel (next upgrade descriptions, stats) is shown.
    info_open: bool,
    /// A tower panel key pressed this frame (main.rs); the panel takes it.
    pub tower_key: Option<TowerKey>,
    /// An owned upgrade being held down: its path and since when (DEVIATIONS.md: hold 1 s to
    /// show its description, tap to hide).
    current_hover: Option<(usize, f64)>,
    /// The tower and path whose owned upgrade's description is showing.
    current_popup: Option<(usize, usize)>,
    /// The panel shows Pops instead of Damage (the player's setting; Damage by default).
    pub show_pops: bool,
    /// Advanced > Numerical Ability Timers (AccessibilitySettings.abilityTimersEnabled): the
    /// seconds left on an ability's cooldown (AbilityButton.ToggleTimerCountVisibility).
    pub(crate) ability_timers: bool,
    /// Advanced > Cash Spent Tracker (ProfileModel.cashSpentTrackerActive): the LeastCashUsed
    /// box by the round counter with the cash spent this game.
    cash_spent_tracker: bool,
    /// Seconds since the upgrade menu opened on the left (lives/cash slide out of its way).
    stats_slide: Option<f32>,
    green: TmpStyle,
    brown: TmpStyle,
    pub(crate) menus: crate::menus::Menus,
    /// The co-op victory screen's players this frame (set by the main loop while it's open).
    pub coop_end_view: Option<crate::coop_end::CoopEndView>,
    /// Co-op: the selected tower's owner (slot) and whether it's the local player's
    /// (TSMThemeDefault.TowerInfoChanged's coopPlayerIcons; TowerManager.CanUpgradeTower and
    /// SellTower only for the owner).
    pub coop_selected_owner: Option<(u8, bool)>,
    /// Local co-op cash and hero slot committed to unconfirmed queued placements.
    pub coop_pending_cash: f64,
    pub coop_pending_hero: bool,
    /// Review Map mode (InGame.isReviewMapMode): the shop shows ReviewMapReturn, nothing can change.
    pub review: bool,
    /// Ability buttons drawn this frame (screen px).
    ability_rects: Vec<Rect>,
    /// AbilitiesPanel (the AbilityMenu along the bottom left) and its buttonPrefab
    /// (StackedAbilityButton); None on installs from before ingame_ui step 10.
    ability_panel: Option<Node>,
    /// BlackBars: the wood around the UIRect; None on installs from before ingame_ui step 16.
    black_bars: Option<Node>,
    ability_button: Option<Node>,
    /// The AbilityMenu's VisibleState 1: the abilities slid away by its arrow button.
    abilities_hidden: bool,
    ability_slide: AbilitySlide,
    pub(crate) graveyard_pip: crate::tower_abilities::GraveyardPip,
    paragon_portraits: HashMap<String, String>,
    pub(crate) sandbox: crate::sandbox::SandboxUi,
    /// Named Monkeys: each tower's key, the panel's name banner and the SetNamePopup.
    pub(crate) named: crate::named_monkeys::NamedUi,
    pub(crate) temple: crate::temple_popup::TemplePopup,
    pub(crate) support: crate::support_popup::SupportPopup,
    pub(crate) welcome: crate::welcome_popup::WelcomePopup,
    /// Rejoin the last co-op match (after closing the game), asked on the home screen.
    pub(crate) rejoin: crate::rejoin_popup::RejoinPopup,
    /// A room link opened while playing (links.rs): join it?
    link: crate::rejoin_popup::RejoinPopup,
    /// The co-op match's connection gone for good: CoopDisconnectedPopup (coop_lost.rs).
    pub(crate) coop_lost: crate::coop_lost::CoopLost,
    /// This player's connection coming back: CoopReconnectingPopup (coop_lost.rs).
    pub(crate) coop_rejoining: crate::coop_lost::CoopRejoining,
    /// Mod shaders' stall / Safe Mode dialog (`shader_guard`).
    shader_dialog: crate::rejoin_popup::RejoinPopup,
    /// Removing a disconnected co-op player: sure? (CoopInGamePlayerPanel.RemoveClicked)
    pub(crate) remove: crate::rejoin_popup::RejoinPopup,
    /// Co-op: "Game Restarted" / "Game Continued", and Home's "Quit Game?".
    pub(crate) coop_notice: crate::rejoin_popup::RejoinPopup,
    pub(crate) coop_quit_ask: crate::rejoin_popup::RejoinPopup,
    /// The selected theme's buttons hidden for a teammate's tower (theme path, child indices).
    tsm_hidden: (String, Vec<Vec<usize>>),
    /// Joining a room with mods: "download them to play?" and the answer, read in the lobby.
    pub(crate) coop_mods: crate::coop_mods_popup::ModsPopup,
    pub(crate) coop_mods_choice: Option<crate::coop_mods_popup::Choice>,
    /// The co-op host's Custom match editor (challenge_editor.rs), and the towers it lists.
    pub(crate) challenge_editor: crate::challenge_editor::ChallengeEditor,
    /// RustTD6's Mod Editor (mod_editor.rs), opened from the Mods page.
    pub(crate) mod_editor: crate::mod_editor::ModEditor,
    pub(crate) challenge_towers: Vec<(String, Option<String>, bool)>,
    pub(crate) insta_towers: Vec<(String, Option<String>, bool)>,
    pub(crate) challenge_done: Option<(rrbtd6_coop::Challenge, Vec<String>)>,
    /// The Custom rules editor's map buttons: pick the match's map next (true: a community custom map).
    pub(crate) coop_map_request: Option<bool>,
    /// The Powers page's Insta Monkeys tab (insta_collection.rs).
    pub(crate) insta_collection: crate::insta_collection::Collection,
    pub(crate) geraldo: crate::geraldo_shop::GeraldoShop,
    /// Corvus's spellbook (TSMThemeCorvus's Spells button).
    pub(crate) spellbook: crate::corvus_spellbook::Spellbook,
    /// The in-game Powers menu (the shop's PowersButton).
    pub(crate) powers: crate::powers_menu::PowersMenu,
    /// GameMessageManager's HelperMessage (InputManager.SetHelperMessage).
    pub(crate) helper: crate::helper_message::HelperMessage,
    /// The mode's start popup (InGame.CheckGameType: CHIMPS, Half Cash, Impoppable, Deflation,
    /// Apopalypse).
    pub(crate) mode_popup: crate::mode_popup::ModePopup,
}

/// Only released taps on the same tile form a double-click. Scroll/pull cancels it.
#[derive(Default)]
struct ShopTap {last:Option<(usize,f64)>}
impl ShopTap {
    fn tap(&mut self,index:usize,now:f64)->bool{
        if self.last.is_some_and(|(old,time)|old==index&&now>=time&&now-time<0.3){self.last=None;true}
        else{self.last=Some((index,now));false}
    }
    fn cancel(&mut self){self.last=None;}
}

/// Shop ScrollRect m_ScrollSensitivity (16:9 UITowers): canvas units per mouse-wheel notch.
pub(crate) const WHEEL_STEP: f32 = 150.0;
/// miniquad reports the raw Windows wheel delta (WHEEL_DELTA = 120 per notch); Unity's
/// scrollDelta counts notches.
const WHEEL_NOTCH: f32 = 120.0;
/// This frame's mouse wheel in notches, as Unity's Input.mouseScrollDelta (ScrollRect moves
/// scrollSensitivity canvas units per notch). Windows reports WHEEL_DELTA per notch; the
/// other platforms' backends already count notches.
pub(crate) fn wheel_notches() -> f32 {
    let y = mouse_wheel().1;
    if cfg!(windows) { y / WHEEL_NOTCH } else { y }
}
/// The wheel sideways (a tilted wheel, a touchpad, a controller's right stick) in notches, to the left as `wheel_notches` is up.
/// (Windows counts to the right, the others to the left.)
pub(crate) fn wheel_across() -> f32 {
    let x = mouse_wheel().0;
    if cfg!(windows) { -x / WHEEL_NOTCH } else { x }
}

/// MainHudLeftAlign "StatsPanel" controller: LeftGroup anchoredPosition.x, sampled over
/// StatsSlideInFromLeft (0.167 s); StatsSlideInFromRight snaps back to the first value.
const STATS_SLIDE: [f32; 11] = [22.0, 225.6, 429.2, 632.8, 836.4, 1040.0, 1034.2, 1019.5, 999.7, 978.6, 960.0];
const STATS_SLIDE_LEN: f32 = 0.1667;

/// AbilitiesPanel's Animators (ui/runtime/AbilitiesPanel.json). As the bar appears both the panel and the row of buttons in it play
/// AbilityPanelShow (AbilityPanelHide backwards): the panel on the real clock, the row on the game's (real vb_HeliPilot_050's `VA` lines); the
/// arrow plays the row's Hide and Show and its own flip.
struct AbilitySlide {
    /// The clips of the panel, of the row of buttons, and of the arrow, by the ratio's prefix; of AbilitiesShifter and of Row1.
    clips: [serde_json::Value; 5],
    /// The upgrade menu's side (AbilityPanelShifter's Side and Row1's VisibleState, `ability_row`), the one before it, and seconds since.
    side: (i32, i32),
    was: (i32, i32),
    sided: f32,
    /// Seconds since the bar appeared, on the real clock.
    shown: Option<f32>,
    /// Seconds the row and the arrow have been in their state, on the game's clock.
    turned: f32,
    step: u64,
}

impl AbilitySlide {
    fn load(prefabs: &Path) -> Self {
        let all = prefabs.parent().map(|ui| boss_hud::clips(ui, "AbilitiesPanel", "AbilitiesPanel")).unwrap_or_default();
        let of = |end: &str| {
            let list: Vec<_> = all["animators"].as_array().into_iter().flatten().filter(|a| a["path"].as_str().is_some_and(|p| p.ends_with(end))).cloned().collect();
            serde_json::json!({ "animators": list })
        };
        let mut panel = of("16:9/Abilities");
        if let (Some(l), Some(more)) = (panel["animators"].as_array_mut(), of("Panel/Abilities4:3")["animators"].as_array()) {
            l.extend(more.iter().cloned());
        }
        Self { clips: [panel, of("/AbilitiesContainer"), of("/AbilitiesButton/Image"), of("/AbilitiesShifter"), of("/Row1")],
            side: (0, 0), was: (0, 0), sided: 1.0, shown: None, turned: 1.0, step: 0 }
    }

    /// The clocks at this picture: `on` while there are abilities, `side` the upgrade menu's (`ability_row`).
    fn run(&mut self, on: bool, step: u64, side: (i32, i32)) {
        let steps = step.saturating_sub(self.step);
        self.step = step;
        self.sided += get_frame_time();
        if side != self.side {
            (self.was, self.side, self.sided) = (self.side, side, 0.0);
        }
        if !on {
            self.shown = None;
        } else if let Some(t) = self.shown.as_mut() {
            *t += crate::particles::real_clock_dt(step).map_or_else(get_frame_time, |dt| if steps > 0 { dt } else { 0.0 });
            self.turned += steps as f32 / 60.0;
        } else {
            (self.shown, self.turned) = (Some(1.0 / 60.0), 1.0 / 60.0);
        }
    }

    fn pose(&self, panel: &mut Node, hidden: bool, four_three: bool) {
        let suffix = if four_three { "4_3" } else { "" };
        let mut play = |k: usize, controller: &str, clip: &str, long: f32, t: f32, back: bool| {
            crate::frontend::apply_animation(panel, &self.clips[k], controller, clip, Some(if back { (long - t).max(0.0) } else { t }));
        };
        let (c, clip) = (format!("AbilityPanel{suffix}"), format!("AbilityPanelHide{suffix}"));
        play(0, &c, &clip, 0.25, self.shown.unwrap_or(1.0), true);
        play(1, &c, &clip, 0.25, self.turned, !hidden);
        play(2, "AbilityButton", "AbilityButtonFlip", 0.1, self.turned, !hidden);
        // AbilityPanelLeft out (and back once the menu has closed); on the right the bar stays.
        let (left, closed) = (self.side.0 == 1, self.side.0 == 0 && self.was.0 == 1);
        let t = if left && self.was.0 == 1 { 1.0 } else { self.sided };
        if left || closed {
            play(3, "AbilityPanelShifter", "AbilityPanelLeft", ROW_SLIDE, t, closed);
        } else {
            play(3, "AbilityPanelShifter", "AbilityPanelIdle", 0.0, 0.0, false);
        }
        // Row1 gives up the room the menu takes.
        if four_three {
            let clip = match self.side.1 { 0 | 1 => "4_3_Slide_In", 2 => "4_3_Slide_In_1", _ => "4_3_Slide_In_2" };
            play(4, "4_3_Slider", clip, ROW_SLIDE, self.sided, false);
        } else {
            let open = self.side.1 > 0;
            play(4, "16_9_Slider", "16_9_Slide_In", ROW_SLIDE, if open == (self.was.1 > 0) { 1.0 } else { self.sided }, !open);
        }
    }
}

/// AbilityPanelLeft and the Row1 clips' length.
const ROW_SLIDE: f32 = 1.0 / 6.0;

/// TowerSelectionMenu.Show @0x180edcfb0: AbilityMenu.OpenLeft(the tower's abilities) @0x180eb1c40 or OpenRight(0) @0x180eb1cf0;
/// closed, ResetPanelPosition @0x180eb2590. The shifter's Side and Row1's VisibleState.
fn ability_row(open_right: Option<bool>, abilities: usize) -> (i32, i32) {
    match open_right {
        None => (0, 0),
        Some(true) => (2, 1),
        Some(false) => (1, abilities as i32 + 1),
    }
}

fn stats_slide_x(t: f32) -> f32 {
    let f = (t / STATS_SLIDE_LEN).clamp(0.0, 1.0) * (STATS_SLIDE.len() - 1) as f32;
    let i = (f as usize).min(STATS_SLIDE.len() - 2);
    STATS_SLIDE[i] + (STATS_SLIDE[i + 1] - STATS_SLIDE[i]) * (f - i as f32)
}

/// BTD6 money text: "$1,400".
pub fn money(v: f64) -> String {
    let digits = format!("{:.0}", v.max(0.0).floor());
    let mut out = String::from("$");
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// UpgradeObject.CheckBlockedPath @0x180ef4780: the highest tier a path can still reach beside the others.
fn reachable_tier(tiers: [u8; 3], path: usize) -> usize {
    if (0..3).any(|p| p != path && tiers[p] > 2) { 2 } else { 5 }
}

fn hide(n: &mut Node, paths: &[&str]) {
    for p in paths {
        n.set_active(p, false);
    }
}

impl Hud {
    pub(crate) fn draw_account_ui(&mut self) {
        let mut ui=std::mem::take(&mut self.account_ui);
        let player=crate::frontend::account_preview::player_name();
        ui.draw_account(self,player.as_deref());
        self.account_ui=ui;
    }

    /// Loads the HUD's prefabs (both sides, shop, tower panel) and their pictures.
    pub async fn load(root: &Path, game: &Game) -> Option<Hud> {
        let mut budget=crate::load_work::Budget::new();
        let dir = root.join("ui").join("prefabs");
        let worker_dir=dir.clone();
        let (mut left,mut right,mut shop,mut tsm,button)=crate::load_work::spawn(move||Some((
            Node::load(&worker_dir.join("MainHudLeftAlign.json"))?,Node::load(&worker_dir.join("MainHudRightAlign.json"))?,
            Node::load(&worker_dir.join("RightPanel.json"))?,Node::load(&worker_dir.join("TowerSelectionMenu.json"))?,
            Node::load(&worker_dir.join("TowerPurchaseButton.json"))?
        ))).await?;
        // MainHudRightAlign.leastCashPrefab (LeastCashUsed: a LeastCashUsedHud), instantiated in
        // the round panel's ExtraUIAnchor (the HUD's top-right point): the Cash Spent Tracker.
        if let (Some(mut lc), Some(panel)) = (Node::load(&dir.join("LeastCashUsed.json")), right.find_mut("Anim/RoundPanel")) {
            lc.name = "LeastCashUsed".into();
            lc.active = false;
            panel.children.push(lc);
            panel.children.push(coop_hud::low_connection_icon());
        }
        // TowerSelectionMenu.GetAdvancedStat: Damage, Pops, Round Placed, Current Value, Cash
        // Spent, Cash Earnt, Lives Gained, each a copy of the Stat row.
        if let Some(content) = tsm.find_mut(&format!("{INFO}/AdvancedStats/Anim/Viewport/Content"))
            && let Some(tpl) = content.children.iter().find(|c| c.name == "Stat").cloned() {
                content.children.retain(|c| c.name != "Stat");
                for i in 0..ADV_STATS {
                    let mut row = tpl.clone();
                    row.name = format!("Stat{i}");
                    content.children.push(row);
                }
            }

        let lg = "LeftGroup/LayoutGroup";
        hide(&mut left, &["LeftGroup/TwitchButton"]);
        for p in ["SoulBarrier", "LivesDrain", "BossRushLives"] {
            left.set_active(&format!("{lg}/HealthGroup/{p}"), false);
        }
        for p in ["ThriveGlow", "CashGoal", "Debt", "DoubleCashMode"] {
            left.set_active(&format!("{lg}/CashGroup/{p}"), false);
        }
        hide(&mut right, &[
            "Anim/RoundPanel/RoundGroup/FastTrack",
            "Anim/RoundPanel/RoundMixUp",
            "Anim/RoundPanel/Checkpoint",
            "Anim/RoundPanel/RogueInventoryBtn",
            "Anim/RoundPanel/RogueQueuedBoostBtn",
            "Anim/RoundPanel/PauseButton/DisabledImg",
            "Anim/RoundPanel/PauseButton/PauseCooldown",
        ]);

        hide(&mut shop, &["ShopMenu3D"]);
        for root in [SHOP, SHOP_BOTTOM] {
            for p in ["UITowersFrontier", "UITowersRogue", "ToggleBloons", "SendRound", "ReviewMapReturn", "EditorBackBtn", "EditorTowerBackBtn", "GoButtonGlowPulse"] {
                shop.set_active(&format!("{root}/{p}"), false);
            }
            shop.set_active(&format!("{root}/PowersButton"), true);
        }
        let portraits = root.join("ui").join("portraits");
        let mut extra = vec![root.join("ui").join("upgrades"), root.join("ui").join("panels")];
        for e in std::fs::read_dir(&portraits).into_iter().flatten().flatten() {
            extra.push(e.path());
        }
        extra.push(root.join("ui/hero_skins"));
        extra.push(root.join("ui/menu_icons"));
        extra.push(root.join("ui/boss_ui"));
        let mut sprites = Sprites::load(root, &extra).await;
        // Tower -> its Paragon portrait sprite (ui/portraits/<tower>/*Paragon*.png).
        let paragon_portraits: HashMap<String, String> = std::fs::read_dir(&portraits)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|d| {
                let tower = d.file_name().to_string_lossy().to_string();
                let f = std::fs::read_dir(d.path()).ok()?.flatten().find(|f| f.file_name().to_string_lossy().contains("Paragon"))?;
                Some((tower, f.file_name().to_string_lossy().trim_end_matches(".png").to_string()))
            })
            .collect();
        let mut buttons = Vec::new();
        {
            for (i, item) in game.shop.iter().enumerate() {
                let mut b = button.clone();
                b.name = format!("Tower{i}");
                hide(&mut b, &["Button/AbleToUpgradeIcon", "Button/TowerCountIcon", "Button/ParagonAvailable"]);
                // TowerPurchaseButton2D.DetermineBackgroundSprite: primary / military / magic /
                // support / hero sprite fields (BigPanels TowerContainer*, not the portrait frames).
                let container = match item.set {
                    2 => "TowerContainerMilitary",
                    4 => "TowerContainerMagic",
                    8 => "TowerContainerSupport",
                    16 => "TowerContainerHero",
                    _ => "TowerContainerPrimary",
                };
                b.set_sprite("Button", Some(container));
                let icon = item.icon.clone().filter(|n| sprites.get(n).is_some()).unwrap_or_else(|| format!("{}Icon", item.id));
                let worn = game.tower_defs.iter().position(|(n, _)| *n == item.id).and_then(|def| game.worn_in_hand(def));
                let icon = worn.and_then(|w| w.swaps.sprites.get(&icon)).filter(|n| sprites.get(n).is_some()).cloned().unwrap_or(icon);
                let icon = squad_picture(&mut sprites, game, &item.id).unwrap_or(icon);
                b.set_sprite("Button/Icon", Some(&icon));
                // The portraits aren't square (e.g. 201x259); the button keeps their shape.
                if let Some(i) = b.find_mut("Button/Icon").and_then(|n| n.img.as_mut()) {
                    i.preserve = true;
                }
                b.set_text("Button/Text", &money(item.cost));
                // Advanced > Show Hotkeys On Shop (ours, DEVIATIONS.md): the tower's key in the
                // top-right corner, styled like the cost; filled in and shown by draw().
                if let Some(mut k) = b.find("Button/Text").cloned() {
                    k.name = "Hotkey".into();
                    k.rt.amin = vec2(1.0, 1.0); k.rt.amax = vec2(1.0, 1.0); k.rt.pivot = vec2(1.0, 1.0);
                    k.rt.pos = vec2(-20.0, -8.0); k.rt.size = vec2(170.0, 84.0);
                    if let Some(t) = k.txt.as_mut() { t.text.clear(); t.size = 68.0; t.auto = false; t.h = 4; t.v = 256; t.wrap = false; }
                    k.active = false;
                    if let Some(btn) = b.find_mut("Button") { btn.children.push(k); }
                }
                buttons.push(b);
                budget.checkpoint().await;
            }
        }
        // Both shop layouts get the same buttons (their grids size the cells).
        for root in [SHOP, SHOP_BOTTOM] {
            if let Some(sorter) = shop.find_mut(&format!("{root}/UITowers/Mask/Sorter")) {
                sorter.children = buttons.clone();
            }
        }

        hide(&mut tsm, &[
            "Ratio/Scaler/Abilities",
            "Ratio/Scaler/InfoPanel",
            "Ratio/Scaler/TowerElements/GeraldoShopContainer",
            "Ratio/Scaler/TowerElements/FrontierTraitsTab",
            "Ratio/Scaler/TowerElements/FrontierTraits",
            "Ratio/Scaler/TowerElements/RemoveTower",
        ]);
        for p in ["SheriffDetails", "HeroDetails", "ParagonDetails", "PowerProDetails"] {
            tsm.set_active(&format!("{TSM_OPTS}/{p}"), false);
        }
        tsm.set_active(&format!("{TSM_OPTS}/TowerDetails"), true);
        for row in 1..=3 {
            let u = format!("{TSM_OPTS}/TowerDetails/UpgradeObject_{row}");
            for p in ["PreviousUpgrade/BeastMergedBg", "PreviousUpgrade/BeastPower", "PreviousUpgrade/Cost", "NextUpgrade/UnlockIcon",
                "NextUpgrade/LockIcon", "NextUpgrade/MonkeyVillageRequirement", "NextUpgrade/CostBeastMerge", "NextUpgrade/NeedsBeasts",
                "NextUpgrade/BeastPowerAdd", "NextUpgrade/RestrictedIcon", "RestrictedPath"] {
                tsm.set_active(&format!("{u}/{p}"), false);
            }
            for t in 1..=5 {
                tsm.set_active(&format!("{u}/TierIndicators/Tier {t}/Restricted"), false);
            }
        }
        // Every theme prefab, shown one at a time for the selected tower's theme.
        let mut themes = Vec::new();
        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            budget.checkpoint().await;
            let f = e.file_name().to_string_lossy().to_string();
            let Some(name) = f.strip_prefix("TSMTheme").and_then(|x| x.strip_suffix(".json")) else { continue };
            let Some(mut theme) = Node::load(&e.path()) else { continue };
            hide(&mut theme, &["TSMCoopPlayerID", "TargetType/Bar",
                "TargetType/Count"]);
            theme.set_sprite("BackgroundImage", Some("PortraitContainerPrimary"));
            theme.name = format!("TSMTheme{name}");
            theme.active = false;
            themes.push(theme);
        }
        if let Some(n) = tsm.find_mut(THEMES) {
            n.children.extend(themes);
        }

        let fonts = Fonts::load(root, &[("Btd6FontTitleSDF", "fonts/title"), ("Btd6FontBodySDF", "fonts/body")]).await;
        // Start reading the cached account now, for the upgrade screen's selection and Paragon panel.
        crate::frontend::account_preview::ensure(root);
        let _ = crate::ui::UPGRADE_ICONS.set(std::fs::read_to_string(root.join("ui/runtime/upgrade_icons.json")).ok()
            .and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default());
        let mut icons = HashMap::new();
        // Ability icons ("...AA"), keyed without "UpgradeIcon" / "Icon" / "AA".
        let mut ability_icons = HashMap::new();
        for e in std::fs::read_dir(root.join("ui").join("upgrades")).into_iter().flatten().flatten() {
            let f = e.file_name().to_string_lossy().to_string();
            if let Some(stem) = f.strip_suffix(".png") {
                icons.insert(icon_key(stem), stem.to_string());
                // (A file kept under its tower, "TechBotPro__TechbotLinkAA", is also found by its
                // own name, as AbilityModel.icon gives it.)
                if let Some((_, bare)) = stem.split_once("__") {
                    icons.entry(icon_key(bare)).or_insert_with(|| stem.to_string());
                }
                if stem.contains("AA") {
                    let k = icon_key(&stem.replace("UpgradeIcon", "").replace("Icon", "").replace("AA", ""));
                    ability_icons.entry(k).or_insert_with(|| stem.to_string());
                }
            }
        }
        // Upgrade text styles: the prefab's green (unlocked) material, and OutlineBrown for locked.
        let green = tsm
            .find(&format!("{TSM_OPTS}/TowerDetails/UpgradeObject_1/NextUpgrade/Cost"))
            .and_then(|n| n.txt.as_ref())
            .map(|t| t.style.clone())
            .unwrap_or_default();
        let brown_c = Color::new(0.290, 0.188, 0.129, 1.0);
        let mut brown = green.clone();
        brown.outline = brown_c;
        if let Some(u) = brown.underlay.as_mut() {
            u.0 = brown_c;
        }
        let worker_root=root.to_owned();let worker_dir=dir.clone();
        let mut right_runtime: serde_json::Value = std::fs::read_to_string(root.join("ui/runtime/RightPanel.json")).ok()
            .and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        for animator in right_runtime["animators"].as_array_mut().into_iter().flatten() {
            for clip in animator["clips"].as_array_mut().into_iter().flatten() {
                for binding in clip["bindings"].as_array_mut().into_iter().flatten() {
                    if let Some(p) = binding["path"].as_str().and_then(|p| p.strip_prefix("RightPanel/")) {
                        binding["path"] = p.to_owned().into();
                    }
                }
            }
        }
        let (mut menus,coop,sandbox,temple,support,(geraldo,spellbook))=crate::load_work::spawn(move||(
            crate::menus::Menus::load(&worker_root),coop_hud::CoopHud::load(&worker_dir),
            crate::sandbox::SandboxUi::load(&worker_dir),crate::temple_popup::TemplePopup::load(&worker_dir),
            crate::support_popup::SupportPopup::load(&worker_dir),(crate::geraldo_shop::GeraldoShop::load(&worker_dir),
            crate::corvus_spellbook::Spellbook::load(&worker_dir))
        )).await;
        let names = game.tower_defs.iter().map(|d| d.0.as_str())
            .chain(game.tower_tiers.iter().flatten().flat_map(|t| t.upgrades.iter().map(|u| u.name.as_str())));
        crate::lang::add_mod_text(&mut menus.loc, &game.mod_text, names);
        Some(Hud {
            shop_keys: None,
            named: crate::named_monkeys::NamedUi::load(root, &dir),
            welcome: crate::welcome_popup::WelcomePopup::load(&dir),
            rejoin: crate::rejoin_popup::RejoinPopup::load(&dir, &menus.loc),
            mode_popup: {
                let mut p = crate::mode_popup::ModePopup::load(&dir, &menus.loc);
                p.start(&game.mode_name, game.sandbox, game.round, game.cash);
                p
            },
            link: crate::rejoin_popup::RejoinPopup::load(&dir, &menus.loc),
            coop_lost: crate::coop_lost::CoopLost::load(&dir, &menus.loc),
            coop_rejoining: crate::coop_lost::CoopRejoining::load(&dir, &menus.loc),
            shader_dialog: crate::rejoin_popup::RejoinPopup::load(&dir, &menus.loc),
            coop_end_view: None,
            coop_selected_owner: None,
            coop_pending_cash: 0.0,
            coop_pending_hero: false,
            review: false,
            remove: crate::rejoin_popup::RejoinPopup::load(&dir, &menus.loc),
            coop_notice: crate::rejoin_popup::RejoinPopup::load(&dir, &menus.loc),
            coop_quit_ask: crate::rejoin_popup::RejoinPopup::load(&dir, &menus.loc),
            tsm_hidden: Default::default(),
            coop_mods: crate::coop_mods_popup::ModsPopup::load(&dir),
            coop_mods_choice: None,
            challenge_editor: crate::challenge_editor::ChallengeEditor::load(root, menus.loc.clone()),
            mod_editor: crate::mod_editor::ModEditor::load(root, menus.loc.clone()),
            challenge_done: None,
            coop_map_request: None,
            // TowerModel.instaIcon of each tier, for the Insta collection's icons.
            insta_collection: crate::insta_collection::Collection::with_icons(game.tower_defs.iter().zip(game.tower_tiers.iter())
                .filter_map(|((id, _), tt)| Some((id.clone(), tt.as_ref()?.tiers.iter()
                    .filter(|(_, t)| !t.insta_icon.is_empty()).map(|(k, t)| (k.clone(), t.insta_icon.clone())).collect()))).collect()),
            // (The Challenge Editor's towers in its order, DailyChallengeModel.towers (as in every challenge the game
            // saves; SortInListOrder @0x180c86390): the player's chosen hero, every hero, the towers.)
            challenge_towers: std::iter::once((crate::community_index::CHOSEN_HERO.to_owned(), None, true))
                .chain(game.heroes.iter().map(|s| (s.id.clone(), s.icon.clone(), true)))
                .chain(game.shop.iter().filter(|s| !s.hero).map(|s| (s.id.clone(), s.icon.clone(), false))).collect(),
            insta_towers: game.shop.iter().filter(|s| !s.modded).map(|s| (s.id.clone(), s.icon.clone(), s.hero)).collect(),
            powers: crate::powers_menu::PowersMenu::load(&dir, root).with_instas(game),
            helper: crate::helper_message::HelperMessage::load(&dir),
            mod_ui:crate::mod_ui::ModUi::load(root),
            account_ui:Default::default(),
            coop,
            boss: boss_hud::BossHud::load(&dir),
            place_btns: placement_buttons::PlaceButtons::load(&dir),
            left,
            right,
            shop,
            right_runtime,
            sandbox_flip: None,
            removeable: None,
            removeable_text: "Removable Cost".into(),
            removeable_rounds: None,
            removable_panel: crate::removable_panel::RemovablePanel::load(root),
            gizmo_text: None,
            inventory_key: None,
            tsm,
            sprites,
            fonts,
            icons,
            ability_icons,
            scale: 1.0,
            shop_sel: 0,
            shop_from: None,
            list: Default::default(),
            shop_bottom: false,
            shop_tap: ShopTap::default(),
            info_open: std::env::var("RRBTD6_INFO").is_ok(),
            tower_key: None,
            current_hover: None,
            current_popup: None,
            // settings.json "show_pops" (the advanced stats' eye button), Damage by default.
            ability_timers: false,
            cash_spent_tracker: false,
            show_pops: std::fs::read_to_string(crate::settings_path(&root))
                .ok()
                .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
                .and_then(|v| v["show_pops"].as_bool())
                .unwrap_or(false),
            stats_slide: None,
            green,
            brown,
            menus,
            ability_rects: Vec::new(),
            ability_panel: Node::load(&dir.join("AbilitiesPanel.json")),
            black_bars: Node::load(&dir.join("BlackBars.json")).map(|mut n| {
                // (The top and bottom ones are the side ones turned a quarter.)
                for bar in ["BlackBarT/Tiled", "BlackBarB/Tiled"] {
                    if let Some(t) = n.find_mut(bar) { t.turns_children = true; }
                }
                n
            }),
            ability_button: Node::load(&dir.join("StackedAbilityButton.json")),
            abilities_hidden: false,
            ability_slide: AbilitySlide::load(&dir),
            graveyard_pip: crate::tower_abilities::GraveyardPip::default(),
            paragon_portraits,
            sandbox,temple,support,geraldo,spellbook,
        })
    }

    /// The prefab's BlackBarL, R, T, B that `which` names, where the window shows any of them.
    fn draw_black_bars(&mut self, l: &crate::render3d::Layout, which: impl Fn(&str) -> bool) {
        let Some(bars) = self.black_bars.as_mut() else { return };
        let (s, canvas_h) = (l.scale, screen_height() / l.scale);
        let ui = R { min: vec2(l.ui.x / s, canvas_h - l.ui.bottom() / s), size: vec2(l.ui.w / s, l.ui.h / s) };
        // (Each ends on a whole pixel, the last one whose middle it covers: the game's overlay canvases aren't multisampled, our window is. With
        // its edge at 25.4 the left one stood two fifths over the map's first column in every picture.)
        let (w, h, d) = (screen_width(), screen_height(), screen_dpi_scale());
        let whole = |v: f32| (v * d - 0.5).ceil() / d;
        let (x0, x1, y0, y1) = (whole(l.ui.x), whole(l.ui.right()), whole(l.ui.y), whole(l.ui.bottom()));
        for k in 0..bars.children.len() {
            let (seen, own) = match bars.children[k].name.as_str() {
                "BlackBarL" => (l.ui.x, Rect::new(0.0, 0.0, x0, h)),
                "BlackBarR" => (w - l.ui.right(), Rect::new(x1, 0.0, w - x1, h)),
                "BlackBarT" => (l.ui.y, Rect::new(0.0, 0.0, w, y0)),
                _ => (h - l.ui.bottom(), Rect::new(0.0, y1, w, h - y1)),
            };
            if seen <= 0.01 || !which(&bars.children[k].name) || own.w <= 0.0 || own.h <= 0.0 {
                continue;
            }
            for (i, b) in bars.children.iter_mut().enumerate() {
                b.active = i == k;
            }
            crate::uitree::set_scissor(Some(own));
            draw_tree(bars, ui, &mut Ctx { sprites: &mut self.sprites, fonts: &self.fonts, scale: s, canvas_h, clip: Some(own) });
            crate::uitree::set_scissor(None);
        }
    }

    /// Everything outside the UIRect (render3d::layout): BlackBars, or on older installs the shop's extra panel (ExtraSide:
    /// UpgradesSlideoutBg_02 tinted 0.9528) under its tiled CornerFill pattern (ExtraSidePattern
    /// colour 0.5377, 0.3757, 0.2004 at 0.2667; ShopMenu4:3's ExtraBottomPattern 0.4811, 0.3326,
    /// 0.1748 at 0.4549; Image type Tiled), tiles at the sprite's canvas size (reference pixels
    /// per unit 10.8 / its ppu).
    pub fn draw_padding(&mut self, l: &crate::render3d::Layout) {
        if self.black_bars.is_some() {
            self.draw_black_bars(l, |_| true);
            return;
        }
        let (w, h) = (screen_width(), screen_height());
        let ui = l.ui;
        let bands = [
            Rect::new(0.0, 0.0, w, ui.y),
            Rect::new(0.0, ui.bottom(), w, h - ui.bottom()),
            Rect::new(0.0, ui.y, ui.x, ui.h),
            Rect::new(ui.right(), ui.y, w - ui.right(), ui.h),
        ];
        // The panel's centre (inside its 9-slice borders), stretched over each band.
        if let Some(bg) = self.sprites.get("UpgradesSlideoutBg_02") {
            let [bl, bb, br, bt] = bg.border;
            let (w0, h0) = (bg.tex.width(), bg.tex.height());
            let src = Rect::new(bl, bt, (w0 - bl - br).max(1.0), (h0 - bt - bb).max(1.0));
            let tint = Color::new(0.9528, 0.9528, 0.9528, 1.0);
            for b in bands.iter().filter(|b| b.w > 0.5 && b.h > 0.5) {
                draw_texture_ex(&bg.tex, b.x, b.y, tint, DrawTextureParams { dest_size: Some(vec2(b.w, b.h)), source: Some(src), ..Default::default() });
            }
        }
        let tint = if l.bottom { Color::new(0.4811, 0.3326, 0.1748, 0.4549) } else { Color::new(0.5377, 0.3757, 0.2004, 0.2667) };
        let Some(sp) = self.sprites.get("CornerFill") else {
            for b in bands.iter().filter(|b| b.w > 0.5 && b.h > 0.5) {
                draw_rectangle(b.x, b.y, b.w, b.h, Color::from_rgba(125, 82, 47, 255));
            }
            return;
        };
        let k = 10.8 / sp.ppu * l.scale;
        let (tw, th) = ((sp.tex.width() * k).max(1.0), (sp.tex.height() * k).max(1.0));
        for b in bands.iter().filter(|b| b.w > 0.5 && b.h > 0.5) {
            // Tiles from the UIRect's corner outwards, clipped to the band.
            let (ox, oy) = (ui.x - ((ui.x - b.x) / tw).ceil() * tw, ui.y - ((ui.y - b.y) / th).ceil() * th);
            let mut y = oy;
            while y < b.bottom() {
                let mut x = ox;
                while x < b.right() {
                    let (x0, y0) = (x.max(b.x), y.max(b.y));
                    let (x1, y1) = ((x + tw).min(b.right()), (y + th).min(b.bottom()));
                    if x1 > x0 && y1 > y0 {
                        let src = Rect::new((x0 - x) / k, (y0 - y) / k, (x1 - x0) / k, (y1 - y0) / k);
                        draw_texture_ex(&sp.tex, x0, y0, tint, DrawTextureParams { dest_size: Some(vec2(x1 - x0, y1 - y0)), source: Some(src), ..Default::default() });
                    }
                    x += tw;
                }
                y += th;
            }
        }
    }

    /// Screen width taken by the tower shop (the map viewport is the rest).
    pub fn panel_px() -> f32 {
        SHOP_W * Self::canvas_scale()
    }

    /// The in-game layout for this window (render3d::layout).
    pub fn layout() -> crate::render3d::Layout {
        crate::render3d::layout(screen_width(), screen_height())
    }

    pub(crate) fn canvas_scale() -> f32 {
        crate::render3d::canvas_scale(screen_width(), screen_height())
    }

    /// True if the point is over a HUD panel or button (map input should ignore it).
    pub fn blocks(&self, p: Vec2) -> bool {
        if self.removable_panel.blocks(p) {
            return true;
        }
        let l = Self::layout();
        self.mod_ui.blocks(p) || l.shop.contains(p) || !l.ui.contains(p) || self.powers.covers(p)
            || self.tsm.find("Ratio/Scaler/BG1").is_some_and(|n| self.tsm.active && n.screen.contains(p))
            || self.tsm.find(INFO).is_some_and(|n| self.tsm.active && n.active && drawn_over(n, p))
            || self.right.rect("Anim/RoundPanel/PauseButton").is_some_and(|r| r.contains(p))
            || self.ability_rects.iter().any(|r| r.contains(p))
            || self.tsm.active && (1..=6).any(|i| self.tsm.active_node(&format!("Ratio/Scaler/Abilities/AbilityButtons/Ability {i}")).is_some_and(|n| n.screen.contains(p)))
            || ["HealthGroup","HealthGroup/Health","CashGroup","CashGroup/Cash","CashGroup/CashIcon"].iter()
                .any(|g|self.left.rect(&format!("LeftGroup/LayoutGroup/{g}")).is_some_and(|r|r.contains(p)))
            || self.sandbox_blocks(p)
            || self.temple_blocks()
            || self.mode_popup.is_open()
            || self.sandbox.typing()
            || self.named.editing()
            // (Any button, wherever it stands: Corvus's Spells, Geraldo's Shop and more lie outside the panel's background. Selecting on
            // the release, the map took the click on Spells too and closed the book again.)
            || self.tsm.press_at(p) || self.right.press_at(p) || self.left.press_at(p)
            || self.geraldo_blocks(p)
            || self.tsm.active && self.tsm.active_node("Ratio/Scaler/TowerElements/GeraldoShopContainer/CloseButtonContainer/CloseButtonAnimation/CloseButton").is_some_and(|n| n.screen.contains(p))
            || self.spellbook_blocks(p)
            || self.coop.blocks(p)
            || self.placement_button_blocks(p)
    }

    /// RRBTD6_AUTOTEST_STOPS: every button of the match's interface over the map, its place, and whether a click there is kept from the map.
    pub fn tell_presses(&self) {
        let mut all = Vec::new();
        for n in [&self.tsm, &self.right, &self.left] { n.presses("", &mut all); }
        self.coop.presses(&mut all);
        let l = Self::layout();
        for (path, r) in all {
            let p = r.center();
            if l.map.contains(p) && !l.shop.contains(p) { eprintln!("press {} {:.0} {:.0} {:.0} {:.0} {path}", if self.blocks(p) { "ui" } else { "MAP" }, p.x, p.y, r.w, r.h); }
        }
        // (And how much of the map takes clicks at all.)
        let grid = (0..40 * 24).map(|i| vec2(l.map.x + l.map.w * (0.5 + (i % 40) as f32) / 40.0, l.map.y + l.map.h * (0.5 + (i / 40) as f32) / 24.0));
        eprintln!("presses: {} of 960 points of the map free", grid.filter(|p| !self.blocks(*p)).count());
    }

    /// The settings the HUD shows by (Advanced > Default).
    pub fn apply_advanced(&mut self, a: &crate::advanced::Advanced) {
        self.ability_timers = a.numerical_timers;
        self.cash_spent_tracker = a.cash_spent;
        // (Screenshots: RRBTD6_ABILITY_TIMERS / RRBTD6_CASH_SPENT_TRACKER =1 or 0 override them.)
        if std::env::var_os("RRBTD6_AUTOTEST").is_some() {
            let env = |k: &str| std::env::var(k).ok().map(|v| v == "1");
            self.ability_timers = env("RRBTD6_ABILITY_TIMERS").unwrap_or(self.ability_timers);
            self.cash_spent_tracker = env("RRBTD6_CASH_SPENT_TRACKER").unwrap_or(self.cash_spent_tracker);
        }
    }

    /// The Cash Spent Tracker: LeastCashUsedHud with no target (GetCurrentTarget's 99999999 while
    /// ProfileModel.cashSpentTrackerActive, so NoTargetSet): CTScoreHud.OnGameStart shows
    /// noScoreSetObj ("No Score Set"), GetDisplayText is "$" + LocalizationManager.FormatInt
    /// (amountUsed) in positiveTextColor (UpdateDisplay), and GetAmountUsed is Simulation.cashSpent
    /// (Simulation.RemoveCash adds TowerBrought, TowerUpgraded, GeraldoPurchase and
    /// MapInteractableUsed spends), updated on every cash change.
    fn cash_spent(&mut self, game: &Game) {
        const LC: &str = "Anim/RoundPanel/LeastCashUsed";
        self.right.set_active(LC, self.cash_spent_tracker);
        if !self.cash_spent_tracker {
            return;
        }
        let a = format!("{LC}/Animated");
        for n in ["Warning", "NewScore", "ScoreDegraded", "Flash"] {
            self.right.set_active(&format!("{a}/{n}"), false);
        }
        self.right.set_active(&format!("{a}/NoScoreSetTxt"), true);
        self.right.set_text(&format!("{a}/Text"), &money(game.stats.cash_spent));
    }

    /// The AbilityMenu (AbilitiesPanel.prefab) along the bottom left: its arrow button, then one
    /// StackedAbilityButton per ability name in Row1 (GridLayoutGroup: 200-unit cells, 40 apart,
    /// from the lower left), laid out inside the UI rect like the game's full-screen canvas.
    ///
    /// Each button (StackedAbilityButton.UpdateButton / CheckCooldown, VERIFIED-DECOMP 58.2
    /// @0x180ed6680 / @0x180ed60e0): ready, the icon is white and the CooldownEffect fill 0;
    /// on cooldown the icon is tinted Color.gray and the CooldownEffect (the orange
    /// CooldownClockFill ring: Filled, Radial360 from the top, counter-clockwise) fills
    /// CooldownRemaining / CooldownTotal, the button not interactable (its GlobalButtonAnimation
    /// Disabled clip tints no Image of this prefab). StackCountIcon shows GetReadyCount when it is
    /// 2 or more. Update (@0x180ed6af0) runs UpdateTimerCount and UpdateCooldownTextColor: with
    /// Numerical Ability Timers on and cooldown left, TimerCount shows the seconds
    /// (LocalizationManager.FormatFloat "F1" below 100 s, "F0" from 100) beside its "s"
    /// SecondsText, both Color.Lerp(white, red, remaining / total).
    fn draw_abilities(&mut self, game: &Game, side: (i32, i32), out: &mut Vec<Action>) {
        self.ability_rects.clear();
        let (Some(mut panel), Some(tpl)) = (self.ability_panel.take(), self.ability_button.clone()) else { return };
        let groups = game.ability_menu();
        let l = Self::layout();
        let s = l.scale;
        let canvas = vec2(screen_width() / s, screen_height() / s);
        let full = R { min: vec2(l.ui.x / s, canvas.y - l.ui.bottom() / s), size: vec2(l.ui.w / s, l.ui.h / s) };
        // RatioEnabler: the 16:9 menu (12 a row) on wide screens, the 4:3 one (8) otherwise.
        let ratio = if l.bottom { "Abilities4:3" } else { "Abilities16:9" };
        panel.set_active("Abilities16:9", !l.bottom);
        panel.set_active("Abilities4:3", l.bottom);
        // AbilityMenu.Show: the panel only while there are abilities.
        panel.active = !groups.is_empty();
        let shifter = if l.bottom { format!("{ratio}/AbilitiesShifter") } else { format!("{ratio}/Abilities/AbilitiesShifter") };
        let row = format!("{shifter}/AbilitiesContainer/Row1");
        let arrow = format!("{shifter}/AbilitiesButton");
        // VisibleState 1: AbilitiesContainer plays AbilityPanelHide (y -2898) and the arrow's
        // Image AbilityButtonFlip (z -180); 0: both at rest.
        if let Some(n) = panel.find_mut(&format!("{arrow}/Image")) {
            n.rt.rot = if self.abilities_hidden { 180.0 } else { 0.0 };
        }
        self.ability_slide.run(panel.active, game.sim_elapsed as u64, side);
        self.ability_slide.pose(&mut panel, self.abilities_hidden, l.bottom);
        // (Once away, and for data from before these Animators at once.)
        let known = self.ability_slide.clips[1]["animators"].as_array().is_some_and(|a| !a.is_empty());
        panel.set_active(&format!("{shifter}/AbilitiesContainer"), !self.abilities_hidden || known && self.ability_slide.turned < 0.25);
        let mut buttons = Vec::with_capacity(groups.len());
        for (i, g) in groups.iter().enumerate() {
            let mut b = tpl.clone();
            b.name = format!("B{i}");
            let ready = g.ready > 0;
            let icon = self.ability_button_icon(game, g);
            b.set_sprite("Icon", icon.as_deref());
            b.set_img_color("Icon", if ready { WHITE } else { Color::new(0.5, 0.5, 0.5, 1.0) });
            if let Some(img) = b.find_mut("CooldownEffect").and_then(|n| n.img.as_mut()) {
                img.fill_amount = if ready || g.off { 0.0 } else { g.frac_left.clamp(0.0, 1.0) };
            }
            b.set_interactable("", ready);
            // GlowPulse: OnTriggerHighlight (tutorial).
            b.set_active("GlowPulse", false);
            let pip = self.graveyard_pip.at(game, g);
            crate::tower_abilities::button_marks(&mut b, "", g, pip);
            b.set_active("StackCountIcon", g.stack >= 2 && !g.no_count);
            b.set_text("StackCountIcon/StackCount", &g.stack.to_string());
            const TIMER: &str = "TimerCountContainer/TimerCount";
            let timer = self.ability_timers && g.secs_left > 0.0;
            b.set_active(TIMER, timer);
            if timer {
                let secs = if g.secs_left >= 100.0 { format!("{:.0}", g.secs_left) } else { format!("{:.1}", g.secs_left) };
                b.set_text(TIMER, &secs);
                let f = g.frac_left.clamp(0.0, 1.0);
                let c = Color::new(1.0, 1.0 - f, 1.0 - f, 1.0);
                b.set_text_color(TIMER, c);
                b.set_text_color(&format!("{TIMER}/SecondsText"), c);
            }
            buttons.push(b);
        }
        if let Some(r) = panel.find_mut(&row) {
            r.children = buttons;
        }
        {
            let mut ctx = Ctx { sprites: &mut self.sprites, fonts: &self.fonts, scale: s, canvas_h: canvas.y, clip: None };
            draw_tree(&mut panel, full, &mut ctx);
        }
        if panel.active {
            if let Some(r) = panel.rect(&arrow) {
                self.ability_rects.push(r);
            }
            if panel.clicked(&arrow) {
                self.abilities_hidden = !self.abilities_hidden;
                self.ability_slide.turned = 0.0;
            }
            for (i, g) in groups.iter().enumerate() {
                let path = format!("{row}/B{i}");
                if let Some(r) = panel.rect(&path) {
                    self.ability_rects.push(r);
                }
                if g.ready > 0 && panel.clicked(&path) {
                    out.push(Action::Ability(g.name.clone()));
                }
            }
        }
        self.ability_panel = Some(panel);
    }

    /// AbilityToSimulation.GetAbilityIcon: the picture on an ability's button.
    pub(crate) fn ability_button_icon(&self, game: &Game, g: &crate::game::AbilityGroup) -> Option<String> {
        let tw = &game.towers[g.tower];
        let tower = &game.tower_defs[tw.def].0;
        // The ability's own icon ("...AA": MonkeyPiratesUpgradeIconAA, RapidShotAA), by the
        // ability's or its upgrade's name; else the upgrade's icon, as the game shows.
        let ab = game.tier(g.tower).and_then(|tr| tr.abilities.iter().find(|a| a.name == g.name));
        let upgrade = ab.map(|a| a.upgrade.clone().unwrap_or_else(|| a.name.clone()));
        let own = std::iter::once(g.name.clone())
            .chain(upgrade.iter().flat_map(|u| [u.clone(), self.menus.loc.get(u).cloned().unwrap_or_default()]))
            .map(|n| n.rsplit('-').next().unwrap_or(&n).to_string())
            .find_map(|n| crate::ui::find_ability_icon(&self.ability_icons, &self.icons, &n));
        let icon = ab.and_then(|a| a.icon.clone()).map(|n| self.icons.get(&icon_key(&n)).cloned().unwrap_or(n)).or(own).or_else(|| {
            let up = game.tower_tiers[tw.def].as_ref()?.upgrades.iter().find(|x| Some(&x.name) == upgrade.as_ref())?;
            up.icon.clone().or_else(|| self.icon(&up.name, tower, up.path, up.tier))
        });
        // EmergencyUnlock.GetAbilityIcon (VERIFIED-DECOMP 58.2 @0x1811628b0): iconActive while on.
        if ab.is_some_and(|a| a.emergency_unlock.is_some()) && game.unlock_following(g.tower) {
            self.icons.get(&icon_key("EmergencyUnlockMkOnAA")).cloned().or(icon)
        } else if ab.is_some_and(|a| a.primordial.is_some()) {
            // PrimordialWrath.GetAbilityIcon (VERIFIED-DECOMP 58.2 @0x181183600; the ability's own icon is empty): iconActive while
            // on, else iconNotActive.
            let name = if game.primordial_on(g.tower) { "RootOfAllNatureIconAA" } else { "RootOfAllNatureWrathIconAA" };
            self.icons.get(&icon_key(name)).cloned().or(icon)
        } else if let Some(name) = ab.and_then(|a| game.next_sentry_icon(g.tower, a)) {
            self.icons.get(&icon_key(name)).cloned().or(icon)
        } else {
            icon
        }
    }

    /// BuffManager.prefab over the selected tower, or the one in hand, at screen `at`: 100-unit icons in rows of up to
    /// four (GridLayoutGroup: cell 100, spacing 12 x 30, lower-centre, filling upward) whose
    /// bottom sits 200 units above the tower, with "x2"... for stacked buffs.
    pub fn draw_buffs(&mut self, at: Vec2, buffs: &[crate::game::Shown]) {
        if buffs.is_empty() {
            return;
        }
        let s = Self::canvas_scale();
        let (cell, sx, sy) = (100.0 * s, 12.0 * s, 30.0 * s);
        let per_row = 4;
        // (BuffPrefab's Text: the title font's own material, dark outline and drop shadow.)
        static STYLE: std::sync::OnceLock<TmpStyle> = std::sync::OnceLock::new();
        let style = STYLE.get_or_init(|| TmpStyle::from_json(&serde_json::json!({"name": "Btd6FontTitleSDF Material", "_FaceDilate": 0.2, "_GradientScale": 6.0,
            "_OutlineWidth": 0.25, "_ScaleRatioA": 0.8333333, "_ScaleRatioC": 0.5104167, "_UnderlayDilate": 0.4, "_UnderlayOffsetY": -0.4,
            "_OutlineColor": [0.1255, 0.0784, 0.0588, 1.0], "_UnderlayColor": [0.1255, 0.0784, 0.0588, 1.0], "keywords": ["OUTLINE_ON", "UNDERLAY_ON"]})));
        for (i, crate::game::Shown { icon, n, active, rounds, full }) in buffs.iter().enumerate() {
            let (row, col) = (i / per_row, i % per_row);
            let in_row = (buffs.len() - row * per_row).min(per_row) as f32;
            let w = in_row * cell + (in_row - 1.0) * sx;
            let x = at.x - w / 2.0 + col as f32 * (cell + sx);
            let y = at.y - 200.0 * s - cell - row as f32 * (cell + sy);
            // BuffIcon.Show: the Active image (at 0, 0), or for a buff that can't act now the
            // Inactive one (BuffPrefab: 11.7 lower, GrayscaleUI material).
            if let Some(sp) = self.sprites.get(icon) {
                let params = DrawTextureParams { dest_size: Some(vec2(cell, cell)), ..Default::default() };
                if *active {
                    draw_texture_ex(&sp.tex, x, y, WHITE, params);
                } else {
                    crate::uitree::with_gray(|| draw_texture_ex(&sp.tex, x, y + 11.7 * s, WHITE, params));
                }
            }
            // BuffIcon.Show (@0x180a41020): "x" + availableBuffCount when it's 1 or more, else
            // the timed mutator's roundsRemaining when above 0 (just the number), else nothing.
            // (TextMaxReached, red: without a count, "x" + unavailableBuffCount.)
            if *n > 0 || *rounds > 0 || *full > 0 {
                let text = if *n > 0 { format!("x{n}") } else if *full > 0 { format!("x{full}") } else { rounds.to_string() };
                // (Auto-sized, 18 to 60, in the icon's width.)
                let wide = self.fonts.fit_size("Btd6FontTitleSDF", &text, 60.0, 0.0).x;
                self.fonts.draw("Btd6FontTitleSDF", &TextBox { gradient: None,
                    text: &text,
                    // (100 x 132.1, its centre 11.7 under the icon's.)
                    rect: Rect::new(x, y - 4.35 * s, cell, 132.1 * s),
                    size: 60.0 * s * (100.0 / wide.max(1.0)).clamp(0.3, 1.0),
                    color: if *n > 0 || *full == 0 { WHITE } else { Color::new(1.0, 0.0, 0.0, 1.0) },
                    h_align: 2,
                    v_align: 1024,
                    style,
                    bold: false,
                    spacing: 0.0,
                });
            }
        }
    }

    /// Advanced > Show Performance Stats: where its panel goes, under the lives and cash (their
    /// left edge, below the lower of the two), or the top-left corner when they aren't shown.
    pub fn perf_anchor(&self) -> Vec2 {
        let s = Self::canvas_scale();
        let groups = ["HealthGroup", "CashGroup"].map(|g| self.left.rect(&format!("LeftGroup/LayoutGroup/{g}")));
        match groups.iter().flatten().copied().reduce(|a, b| a.combine_with(b)) {
            Some(r) => vec2(r.x.max(20.0 * s), r.bottom() + 80.0 * s),
            None => vec2(40.0 * s, 300.0 * s),
        }
    }

    /// Floating world text (CashUp / LivesUp prefabs): the title font with a black outline,
    /// centred on `at` (screen px), `size` in canvas units.
    pub fn float_text(&self, text: &str, at: Vec2, size: f32, color: Color) {
        let style = TmpStyle {
            outline: Color::new(0.0, 0.0, 0.0, color.a),
            outline_width: 0.25,
            face_dilate: 0.2,
            ratio_a: 0.8333,
            ratio_c: 0.5104,
            ..Default::default()
        };
        let s = Self::canvas_scale();
        let (w, h) = (600.0 * s, 200.0 * s);
        self.fonts.draw("Btd6FontTitleSDF", &TextBox { gradient: None,
            text,
            rect: Rect::new(at.x - w / 2.0, at.y - h / 2.0, w, h),
            size: size * s,
            color,
            h_align: 2,
            v_align: 512,
            style: &style,
            bold: false,
            spacing: 0.0,
        });
    }

    /// An effect's world-space TextMeshPro (particles::WorldText) projected to `rect` (screen),
    /// `px` per em, in its gradient (or face colour) and TMP alignment, with the outline and drop shadow of
    /// Btd6FontTitleSDFOutline*_WorldSpace in this colour (alpha 0: the body font, plain).
    pub fn effect_text(&self, text: &str, rect: Rect, px: f32, gradient: [Color; 4], h_align: u32, v_align: u32, outline: [f32; 4]) {
        // (The letters' own alpha is on the outline too, in the shader: here as well it faded twice as fast as they did.)
        let (color, plain) = (Color::new(outline[0], outline[1], outline[2], 1.0), TmpStyle::default());
        let outlined = TmpStyle {
            outline: color,
            underlay: Some((color, vec2(0.0, -0.4), 0.4, 0.0)),
            outline_width: 0.25,
            face_dilate: 0.2,
            ratio_a: 0.8333,
            ratio_c: 0.5104,
            ..Default::default()
        };
        let (font, style) = if outline[3] > 0.0 { ("Btd6FontTitleSDF", &outlined) } else { ("Btd6FontBodySDF", &plain) };
        self.fonts.draw(font, &TextBox { gradient: Some(gradient),
            text,
            rect,
            size: px,
            color: WHITE,
            h_align: h_align as i64,
            v_align: v_align as i64,
            style,
            bold: false,
            spacing: 0.0,
        });
    }

    /// The pictures the tower panel opens with for tower type `def` at `tiers` (its portrait first), to be read before they are shown: a
    /// portrait takes 8 ms. One left out here is read when it is drawn.
    pub fn panel_art(&self, game: &Game, def: usize, tiers: [u8; 3]) -> Vec<String> {
        let Some(tt) = game.tower_tiers.get(def).and_then(|t| t.as_ref()) else { return Vec::new() };
        let name = &game.tower_defs[def].0;
        let mut out: Vec<String> = tt.by_tiers(tiers).map(|t| t.portrait.clone()).filter(|p| !p.is_empty())
            .into_iter()
            .chain(game.hero_def(def).into_iter().flat_map(|_| (1..=tiers[0]).rev().map(|l| format!("{name}PortraitLvl{l}")).chain([format!("{name}Portrait")])))
            .find(|n| self.sprites.has(n)).into_iter().collect();
        for u in &tt.upgrades {
            if game.hero_def(def).is_none() && u.path < 3 && u.tier == tiers[u.path] as usize {
                out.extend(u.icon.clone().or_else(|| self.icon(&u.name, name, u.path, u.tier)));
            }
        }
        out
    }

    fn icon(&self, name: &str, tower: &str, path: usize, tier: usize) -> Option<String> {
        find_icon(&self.icons, name, tower, path, tier)
    }

    /// BloonMenu.Toggle / Show: opening the panel clears selection.
    /// Keep this handoff in one place so the HUD and the game agree in the same frame.
    pub fn toggle_sandbox(&mut self, selected: &mut Option<usize>) {
        self.sandbox.open = !self.sandbox.open;
        if self.sandbox.open {
            *selected = None;
        }
    }

    /// A room link opened while playing: asks whether to join it (this co-op match stays
    /// rejoinable; a game on your own ends, as there's no saving games in progress).
    pub fn offer_link(&mut self, code: &str, coop: bool) {
        let room = rrbtd6_coop::codes::normalize(code).map(|c| format!(" {}", rrbtd6_coop::codes::display(&c))).unwrap_or_default();
        let body = if coop {
            crate::lang::ours_fmt("Join your friend's co-op room{0}? You can come back to this match later from the Co-op screen.", &[&room])
        } else {
            crate::lang::ours_fmt("Join your friend's co-op room{0}? This game ends.", &[&room])
        };
        self.link.ask(&crate::lang::ours("Join Co-op"), &body, "Join", &crate::lang::ours("Not Now"));
    }
    /// The room link offer over the paused game: the answer on the frame it closes.
    /// Mod shaders (`shader_guard`): the stall / Safe Mode dialog over everything, and the
    /// toasts at the top of the screen. Menus and matches both call it, last in the frame.
    pub fn draw_shader_guard(&mut self, root: &std::path::Path) {
        if let Some((title, body, ok, cancel)) = crate::shader_guard::take_new() {
            match cancel {
                Some(c) => self.shader_dialog.ask(&title, &body, &ok, &c),
                None => self.shader_dialog.ask_ok(&title, &body, &ok),
            }
        }
        let toasts = crate::shader_guard::toasts();
        if !toasts.is_empty() {
            let s = Self::canvas_scale();
            let (w, h) = ((screen_width() * 0.6).min(1700.0 * s), 100.0 * s);
            for (i, (text, a)) in toasts.iter().enumerate() {
                let y = screen_height() * 0.13 + i as f32 * (h + 14.0 * s);
                let x = (screen_width() - w) / 2.0;
                draw_rectangle(x, y, w, h, Color::new(0.08, 0.06, 0.04, 0.82 * a));
                draw_rectangle_lines(x, y, w, h, (6.0 * s).max(2.0), Color::new(1.0, 0.78, 0.25, 0.9 * a));
                let style = TmpStyle { outline: Color::new(0.0, 0.0, 0.0, *a), outline_width: 0.2, face_dilate: 0.1, ..Default::default() };
                self.fonts.draw("Btd6FontTitleSDF", &TextBox { gradient: None, text, rect: Rect::new(x + 20.0 * s, y, w - 40.0 * s, h),
                    size: 50.0 * s, color: Color::new(1.0, 1.0, 1.0, *a), h_align: 2, v_align: 512, style: &style, bold: false, spacing: 0.0 });
            }
        }
        if !self.shader_dialog.is_open() { return; }
        let l = Self::layout();
        let s = l.scale;
        let canvas = vec2(screen_width() / s, screen_height() / s);
        let full = R { min: vec2(l.ui.x / s, canvas.y - l.ui.bottom() / s), size: vec2(l.ui.w / s, l.ui.h / s) };
        let mut ctx = Ctx { sprites: &mut self.sprites, fonts: &self.fonts, scale: s, canvas_h: canvas.y, clip: None };
        if let Some(choice) = self.shader_dialog.draw(full, &mut ctx) {
            crate::shader_guard::answer(root, choice == crate::rejoin_popup::RejoinChoice::Rejoin);
        }
    }

    pub fn draw_link_offer(&mut self) -> Option<crate::rejoin_popup::RejoinChoice> {
        if !self.link.is_open() { return None; }
        let l = Self::layout();
        let s = l.scale;
        let canvas = vec2(screen_width() / s, screen_height() / s);
        let full = R { min: vec2(l.ui.x / s, canvas.y - l.ui.bottom() / s), size: vec2(l.ui.w / s, l.ui.h / s) };
        let mut ctx = Ctx { sprites: &mut self.sprites, fonts: &self.fonts, scale: s, canvas_h: canvas.y, clip: None };
        self.link.draw(full, &mut ctx)
    }

    /// Draws one of the co-op popups (`coop_notice`, `coop_quit_ask`): the answer on the frame it closes.
    pub fn draw_coop_popup(&mut self, quit: bool) -> Option<crate::rejoin_popup::RejoinChoice> {
        let popup = if quit { &mut self.coop_quit_ask } else { &mut self.coop_notice };
        if !popup.is_open() { return None; }
        let l = Self::layout();
        let s = l.scale;
        let canvas = vec2(screen_width() / s, screen_height() / s);
        let full = R { min: vec2(l.ui.x / s, canvas.y - l.ui.bottom() / s), size: vec2(l.ui.w / s, l.ui.h / s) };
        let mut ctx = Ctx { sprites: &mut self.sprites, fonts: &self.fonts, scale: s, canvas_h: canvas.y, clip: None };
        popup.draw(full, &mut ctx)
    }

    /// NetworkedUnityToSimulation.CoopShowPopUpForOtherPlayers @0x1807ef310: another player restarted or
    /// continued. (Both bodies are the game's "continued" text.)
    pub fn coop_resumed(&mut self, continued: bool) {
        let text = |k: &str, d: &str| self.menus.loc.get(k).cloned().unwrap_or_else(|| d.to_owned());
        let title = if continued { text("GameContinuedTitle", "Game Continued") } else { text("GameRestartedTitle", "Game Restarted") };
        let (body, ok) = (text("GameContinuedDescription", "Game has been continued by another player."), text("OK", "OK"));
        self.coop_notice.ask_ok(&title, &body, &ok);
    }

    /// Pause > Home in a co-op match (PauseScreen.TryQuitToMenu @0x180904d80): "Quit Game?" with OK / Cancel.
    /// The body is ours: leaving this way is for good, and what was theirs goes to the others.
    pub fn coop_ask_quit(&mut self) {
        let text = |k: &str, d: &str| self.menus.loc.get(k).cloned().unwrap_or_else(|| d.to_owned());
        let (title, ok, cancel) = (text("Quit Game", "Quit Game?"), text("OK", "OK"), text("Cancel", "Cancel"));
        let body = crate::lang::ours("If you leave now, you can't rejoin this game, and your towers and cash go to the other players. Are you sure?");
        self.coop_quit_ask.ask(&title, &body, &ok, &cancel);
    }

    /// CoopDisconnectedPopup over the stopped co-op match: the choice on the frame it's made.
    pub fn draw_coop_lost(&mut self) -> Option<crate::coop_lost::LostChoice> {
        if !self.coop_lost.is_open() { return None; }
        let l = Self::layout();
        let s = l.scale;
        let canvas = vec2(screen_width() / s, screen_height() / s);
        let full = R { min: vec2(l.ui.x / s, canvas.y - l.ui.bottom() / s), size: vec2(l.ui.w / s, l.ui.h / s) };
        let mut ctx = Ctx { sprites: &mut self.sprites, fonts: &self.fonts, scale: s, canvas_h: canvas.y, clip: None };
        self.coop_lost.draw(full, &mut ctx)
    }

    /// CoopReconnectingPopup over the waiting match (coop_lost.rs); true once Quit Game? is confirmed.
    pub fn draw_coop_rejoining(&mut self) -> bool {
        if !self.coop_rejoining.is_open() { return false; }
        let l = Self::layout();
        let s = l.scale;
        let canvas = vec2(screen_width() / s, screen_height() / s);
        let full = R { min: vec2(l.ui.x / s, canvas.y - l.ui.bottom() / s), size: vec2(l.ui.w / s, l.ui.h / s) };
        let mut ctx = Ctx { sprites: &mut self.sprites, fonts: &self.fonts, scale: s, canvas_h: canvas.y, clip: None };
        self.coop_rejoining.draw(full, &mut ctx)
    }

    /// Draws the HUD (shop, tower panel, top bar) and returns what was clicked.
    pub fn draw(&mut self, game: &Game, mut selected: Option<usize>, placing: Option<usize>, speed: u32, auto_start: bool) -> Vec<Action> {
        self.mod_ui.sync(game, selected, game.mod_view_slot());
        // (The co-op Disconnected popup over the match: nothing under it takes clicks.)
        crate::uitree::block_input(self.mod_ui.modal() || self.coop_lost.is_open() || self.coop_rejoining.is_open());
        // The sandbox bloon menu and the open Powers menu sit over the shop: what's under them
        // takes no clicks (their own buttons are handled after, unblocked).
        let m0: Vec2 = mouse_position().into();
        if self.sandbox_blocks(m0) || self.powers.covers(m0) {
            crate::uitree::block_input(true);
        }
        let mut out = Vec::new();
        // The UIRect (render3d::layout) in canvas units, y up: the HUD trees lay out inside it.
        let l = Self::layout();
        let s = l.scale;
        self.scale = s;
        let canvas = vec2(screen_width() / s, screen_height() / s);
        let full = R { min: vec2(l.ui.x / s, canvas.y - l.ui.bottom() / s), size: vec2(l.ui.w / s, l.ui.h / s) };
        let map = R { min: vec2(l.map.x / s, canvas.y - l.map.bottom() / s), size: vec2(l.map.w / s, l.map.h / s) };

        // Lives / cash / round.
        let lg = "LeftGroup/LayoutGroup";
        let (hide_lives,hide_round)=self.mod_ui.hidden_readouts(game);
        self.left.set_active("LeftGroup/LayoutGroup/HealthGroup",!hide_lives);
        self.right.set_active("Anim/RoundPanel/RoundGroup",!hide_round);
        // HealthDisplay.OnUpdate (@0x180e31200): "{0}" of FormatFloat(health, "N0"); below 0, 0.
        self.left.set_text(&format!("{lg}/HealthGroup/Health"), &crate::tower_xp::format_n0(game.lives.max(0.0)));
        // ShieldDisplay.OnUpdate (VERIFIED-DECOMP @0x180ac6d60): shown while the shield is above 0,
        // text "+" + shield.ToString().
        self.left.set_active(&format!("{lg}/HealthGroup/ManaShield/HideMe"), game.shield + game.extra_shield > 0.0);
        if game.shield + game.extra_shield > 0.0 {
            self.left.set_text(&format!("{lg}/HealthGroup/ManaShield/HideMe/ShieldTxt"), &format!("+{}", game.shield + game.extra_shield));
        }
        self.left.set_text(&format!("{lg}/CashGroup/Cash"), &money(game.cash));
        // Simulation.ThriveStatusChanged: ThriveGlow by the cash while a Thrive runs.
        self.left.set_active(&format!("{lg}/CashGroup/ThriveGlow"), !game.thrives.is_empty());
        self.sandbox_resources(game,&mut out);
        self.cash_spent(game);
        let round = (game.round + 1).min(game.total_rounds());
        // RoundDisplay.OnUpdate (@0x180e34c80): a boss match shows the round alone, without the last one.
        let round_text=if game.sandbox||game.freeplay||game.boss_event().is_some(){round.to_string()}else{format!("{round}/{}",game.total_rounds())};
        self.right.set_text("Anim/RoundPanel/RoundGroup/Round/Value", &round_text);

        // Shop: Go / fast-forward state, affordability, hovered tower name. Below 14:9 the game
        // shows ShopMenu4:3 (the bottom bar) instead of ShopMenu16:9.
        let shop_root = if l.bottom { SHOP_BOTTOM } else { SHOP };
        self.shop.set_active(SHOP, !l.bottom);
        // SECTION: shop bar: shown, sandbox, animations
        self.shop.set_active(SHOP_BOTTOM, l.bottom);
        if self.shop_bottom != l.bottom {
            self.shop_bottom = l.bottom;
            self.shop_tap.cancel();
            self.list.reset();
        }
        // Sandbox: the ToggleBloons button opens the bloon menu.
        let tb = format!("{shop_root}/ToggleBloons");
        let tray=self.mod_ui.uses_tray() && !self.review;
        if tray!=self.powers.using_tray {
            self.powers.using_tray=tray;
            self.powers.open=tray && std::env::var_os("RRBTD6_AUTOTEST").is_some()
                && std::env::var_os("RRBTD6_HUD_POWERS").is_some();
            self.powers.changed=self.powers.open.then(get_time);
            self.mod_ui.set_tray_open(false);
        }
        self.shop.set_active(&tb, game.sandbox || tray);
        // HYPOTHESIS P-SANDBOXPOWERSBTN: in sandbox ToggleBloons takes the PowersButton's rect (the
        // prefab's two rects coincide) and the bloon menu's SBPowersBtn opens the Powers instead.
        self.shop.set_active(&format!("{shop_root}/PowersButton"), !game.sandbox && !tray);
        // RightMenu.SetPowersInteractable (@0x180e34460): powers off (ArePowersAllowed is false in
        // CHIMPS, mode_name "CHIMPS") makes the button non-interactable and shows its strikethrough.
        let powers_off = !game.sandbox && game.chimps();
        review_shop(&mut self.shop, &shop_root, self.review, powers_off);
        if let Some(began)=self.powers.changed.filter(|_|tray){
            self.sandbox_flip=Some((self.powers.open,began));
        }
        if game.sandbox && !self.review && self.shop.clicked(&tb) {
            self.toggle_sandbox(&mut selected);
            self.sandbox_flip = Some((self.sandbox.open, get_time()));
            if self.sandbox.open {
                out.push(Action::Close);
            }
        }
        if let Some((open, began)) = self.sandbox_flip {
            let clip = if open { "BloonsPanelFlip" } else { "BloonsPanelFlipBack" };
            let ctrl = if l.bottom { "BloonsIpadPanelFlip" } else { "BloonsPanelFlip" };
            let clip_name = if l.bottom {
                if open { "BloonsIpadPanelFlip" } else { "BloonsIpadPanelFlipBack" }
            } else {
                clip
            };
            if crate::frontend::apply_animation(&mut self.shop, &self.right_runtime, ctrl, clip_name, Some((get_time() - began) as f32)) {
                self.sandbox_flip = None;
            }
        }
        let go = format!("{shop_root}/FastFoward-Go");
        // Sandbox: the button only toggles fast forward (rounds come from the sandbox menu's
        // round field and its send arrow).
        let running = game.round_active || game.sandbox;
        self.shop.set_active(&format!("{go}/Go"), !running);
        self.shop.set_active(&format!("{go}/FastForwardOff"), running && speed == 1);
        self.shop.set_active(&format!("{go}/FastForwardOn"), running && speed > 1);
        if self.review && self.shop.clicked(&format!("{shop_root}/ReviewMapReturn/ReviewMapBtn")) {
            out.push(Action::ReviewReturn);
        }
        // Shop list: a ScrollRect inside its RectMask2D (wheel, drag with inertia). A press
        // that turns into a drag doesn't click the tower under it.
        let list = format!("{shop_root}/UITowers/Mask");
        let m: Vec2 = mouse_position().into();
        let dt = get_frame_time().min(0.1);
        let mut step = crate::placing::ShopStep::default();
        if let (Some(view), Some(sorter)) = (self.shop.find(&list), self.shop.find(&format!("{list}/Sorter"))) {
            // ScrollRect: vertical in ShopMenu16:9, horizontal in ShopMenu4:3 (OnScroll turns the
            // wheel into x there: wheel up moves the content left).
            let horizontal = l.bottom;
            let max = if horizontal { sorter.rt.size.x - view.screen.w / s } else { sorter.rt.size.y - view.screen.h / s }.max(0.0);
            // The sandbox bloon menu slides over the shop and takes its clicks: a double-click there
            // opened the Upgrades screen of the tile underneath.
            let over = view.screen.contains(m) && !self.powers.covers(m) && !self.sandbox_blocks(m)
                // (ReviewMapReturn's panel lies over the list's lower end and takes its clicks.)
                && !(self.review && self.shop.rect(&format!("{shop_root}/ReviewMapReturn")).is_some_and(|r| r.contains(m)));
            if is_mouse_button_pressed(MouseButton::Left)&&!over{self.shop_tap.cancel();}
            // SECTION: shop: pressing a tower, scrolling (placing.rs)
            step = self.list.step(crate::placing::ShopInput { mouse: m, pressed: is_mouse_button_pressed(MouseButton::Left),
                down: is_mouse_button_down(MouseButton::Left), over, horizontal,
                wheel: if horizontal { 1.0 } else { -1.0 } * wheel_notches() * WHEEL_STEP, scale: s, max, dt });
            if step.not_a_tap { self.shop_tap.cancel(); }
            if step.scrolled { out.push(Action::ShopScrolled); }
        }
        let tap = step.tap;
        if let Some(sorter) = self.shop.find_mut(&format!("{list}/Sorter")) {
            if l.bottom {
                sorter.rt.pos.x = -self.list.scroll;
                sorter.rt.pos.y = 0.0;
            } else {
                sorter.rt.pos.x = 0.0;
                sorter.rt.pos.y = self.list.scroll;
            }
        }
        // SECTION: shop: keys, clicks on a tower or power
        if let Some(def) = placing
            && let Some(i) = game.shop.iter().position(|it| it.id == game.tower_defs[def].0) {
                self.shop_sel = i;
            }
        // Selecting a placed tower picks its shop tile and title too, and they stay after it is let
        // go (real 58.2 pictures; a hero who isn't in the shop leaves them as they were).
        let picked = selected.and_then(|t| game.towers.get(t));
        if picked.map(|t| t.id) != self.shop_from {
            self.shop_from = picked.map(|t| t.id);
            if let Some(i) = picked.and_then(|t| game.shop.iter().position(|it| it.id == game.tower_defs[t.def].0)) {
                self.shop_sel = i;
            }
        }
        for (i, item) in game.shop.iter().enumerate() {
            let b = format!("{list}/Sorter/Tower{i}");
            // TowerPurchaseButton.Update: cost = UnityToSimulation.GetTowerCost (the difficulty's
            // multiplier, inventory discounts, free towers); UpdateCost writes "$" + cost, or at
            // 0 GetText("Free") + (" x" + count when more than one is free).
            let def = game.tower_defs.iter().position(|d| d.0 == item.id);
            let cost = def.map_or(item.cost, |d| game.shop_cost(d));
            let text = if cost > 0.0 { money(cost) } else {
                let free = def.map_or(0, |d| game.free_tower_count(d));
                let label = self.menus.loc.get("Free").map_or("Free", String::as_str);
                if free > 1 { format!("{label} x{free}") } else { label.to_owned() }
            };
            self.shop.set_text(&format!("{b}/Button/Text"), &text);
            let afford = (game.cash - self.coop_pending_cash) >= cost;
            // TowerPurchaseButton2D.SetNotEnoughCash: bg and icon get the GrayscaleUI material,
            // the cost text notEnoughCashTextColor (1, 0, 0).
            // LockTowerModModel / LockTowerSetModModel: SetLocked shows the lock over a grey tile.
            let locked = game.locked.contains(&item.id);
            // One hero per game: once it's placed its tile is greyed out and can't be picked up.
            // (Co-op: each player's own hero, UnityToSimulation.IsTowerPlaced(owner).)
            let hero_out = item.hero && (self.coop_pending_hero || game.towers.iter().any(|t| game.hero_def(t.def).is_some() && game.is_mine(t.id)));
            self.shop.set_active(&format!("{b}/Button/Locked"), locked);
            // P-SHOPUNAVAILABLE (VERIFIED-DECOMP TowerPurchaseButton.GetLockedState 58.2 @0x180e44820 ->
            // TowerPurchaseButton2D.SetUnavailable @0x180e3f240): none of it left (UnityToSimulation.HasTowerInventory: the hero
            // is out, a challenge's limit is reached): grey, no price, and it can't be taken. RRBTD6_NO_SHOPUNAVAILABLE.
            // (Review Map: GetLockedState 1, the purchases are locked: the same look.)
            let none_left = self.review || hero_out || def.is_some_and(|d| game.challenge_room(d) == Some(0));
            let (none_left, price) = if std::env::var_os("RRBTD6_NO_SHOPUNAVAILABLE").is_some() { (hero_out, true) } else { (none_left, !none_left) };
            self.shop.set_active(&format!("{b}/Button/Text"), !locked && price);
            self.shop.set_img_gray(&format!("{b}/Button"), !afford || locked || none_left);
            self.shop.set_img_gray(&format!("{b}/Button/Icon"), !afford || locked || none_left);
            self.shop.set_text_color(&format!("{b}/Button/Text"), if afford { WHITE } else { Color::new(1.0, 0.0, 0.0, 1.0) });
            self.shop.set_active(&format!("{b}/Button/Selected"), self.shop_sel == i);
            let key = self.shop_keys.as_ref().and_then(|m| if item.hero { m.get("hero") } else { m.get(&format!("tower:{}", item.id)) }).copied();
            self.shop.set_active(&format!("{b}/Button/Hotkey"), key.is_some());
            if let Some(k) = key { self.shop.set_text(&format!("{b}/Button/Hotkey"), crate::keybinds::key_name(k.key)); }
            let hit = self.shop.rect(&format!("{b}/Button"));
            let tapped = tap.is_some_and(|p| hit.is_some_and(|r| r.contains(p) && r.contains(m))) && !self.powers.covers(m);
            // TowerPurchaseButton.ButtonActivated @0x180e441d0 on the press: only a button that can be
            // bought (GetLockedState 5) primes.
            let pressed = step.press.is_some_and(|p| hit.is_some_and(|r| r.contains(p))) && !self.powers.covers(m);
            if pressed && afford && !locked && !none_left && let Some(def) = def {
                self.shop_sel = i;
                out.push(Action::Prime(def));
            }
            if tapped {
                self.shop_sel = i;
                if self.shop_tap.tap(i,get_time())&&!item.hero {
                    out.push(Action::Upgrades(i));
                }
            }
        }
        let sel_name = game.shop.get(self.shop_sel).map(|it| self.menus.loc.get(&it.id).cloned().unwrap_or_else(|| crate::spaced(&it.id))).unwrap_or_default();
        self.shop.set_text(&format!("{shop_root}/TowerSelected/Text"), &sel_name);
        if self.shop.clicked(&go) {
            out.push(Action::Go);
        }
        let powers_button=format!("{shop_root}/PowersButton");
        // While the Powers menu is out, the button shows the way back to the monkeys.
        self.shop.set_sprite(&powers_button, Some(if self.powers.open { "MonkeysBtn" } else { "PowersBtnSquare" }));
        if !game.sandbox && !self.review && !(game.chimps() && !tray) && self.shop.clicked(if tray { &tb } else { &powers_button }) {
            // RightMenu.TogglePowersMenu's clickSound.
            crate::ui_sound::play("RightMenu.clickSound", 1.0, "RightMenu.TogglePowersMenu");
            self.toggle_powers();
        }
        if let Some(began) = self.powers.changed.filter(|_|!tray) {
            let clip = if self.powers.open { "AbilityPanelFlip" } else { "AbilityPanelFlipBack" };
            crate::frontend::apply_animation(&mut self.shop, &self.right_runtime, "AbilityPanelFlip", clip, Some((get_time() - began) as f32));
        }
        if self.right.clicked("Anim/RoundPanel/PauseButton") {
            out.push(Action::Pause);
        }
        if !self.review && self.shop.clicked(&format!("{shop_root}/UpgradeTreeButton")) {
            // Heroes have their own screen; show the first tower instead.
            let i = if game.shop.get(self.shop_sel).is_some_and(|it| !it.hero) {
                self.shop_sel
            } else {
                game.shop.iter().position(|it| !it.hero).unwrap_or(0)
            };
            out.push(Action::Upgrades(i));
        }

        // Upgrade menu. (Geraldo's shop, when shown, lies over it: its buttons take no clicks.)
        crate::uitree::block_input(self.mod_ui.modal() || self.geraldo.covers(mouse_position().into())
            || self.spellbook.covers(mouse_position().into()));
        // SECTION: tower panel (TSMThemeDefault): which tower, its theme
        let tw = selected.and_then(|t| game.towers.get(t).map(|tw| (t, tw)));
        self.tsm.active = tw.is_some();
        // MainHudRightAlign "OpenRight" state: the round panel slides left of an open menu.
        let menu_w = self.tsm.find("Ratio/Scaler/BG1").map_or(0.0, |n| n.screen.w / s);
        let open_right = tw.is_some_and(|(_, tw)| tw.pos[0] < (game.bounds.0[0] + game.bounds.1[0]) / 2.0);
        self.right.rt.pos.x = -25.0 - if open_right { menu_w } else { 0.0 };
        if self.powers.panel_on_right(open_right) {
            out.push(Action::Close);
        }
        self.stats_slide = (tw.is_some() && !open_right).then(|| self.stats_slide.map_or(0.0, |t| t + dt));
        if let Some(g) = self.left.find_mut("LeftGroup") {
            g.rt.pos.x = self.stats_slide.map_or(STATS_SLIDE[0], stats_slide_x);
        }
        if let Some((t, tw)) = tw {
            let x = if open_right { 1.0 } else { 0.0 };
            self.tsm.rt.amin.x = x;
            self.tsm.rt.amax.x = x;
            self.tsm.rt.pivot.x = x;
            let (name, _) = &game.tower_defs[tw.def];
            let pdef = game.tower_tiers[tw.def].as_ref().and_then(|x| x.paragon.clone());
            // This tier's theme (towerSelectionMenuThemeId), the only one shown.
            // The Boomerang paragon's model keeps AmbidextrousRangs, but the game shows it no hand
            // buttons (observed in game; TSMThemeAmbidextrousRangs' decompile doesn't show why).
            let mut theme_id = game.tier(t).map(|x| x.tsm_theme.clone()).filter(|id| !(tw.paragon.is_some() && id == "AmbidextrousRangs")).unwrap_or_default();
            if self.tsm.find(&theme_path(&theme_id)).is_none() {
                theme_id.clear();
            }
            let th = theme_path(&theme_id);
            // (A teammate's tower last drawn hid buttons: back as they were, for the code below to set.)
            let (hidden_in, hidden) = std::mem::take(&mut self.tsm_hidden);
            if let Some(n) = self.tsm.find_mut(&hidden_in) { show_again(n, &hidden); }
            if let Some(n) = self.tsm.find_mut(THEMES) {
                for c in &mut n.children {
                    c.active = th.ends_with(&format!("/{}", c.name));
                }
            }
            // TSMThemeDefault.TowerInfoChanged (VERIFIED-DECOMP @0x180b8fa60): in co-op the owner's
            // PlayerIcon (player number slot + 1) is the one shown.
            let owner = self.coop_selected_owner;
            self.tsm.set_active(&format!("{th}/TSMCoopPlayerID"), owner.is_some());
            for k in 0..4u8 {
                self.tsm.set_active(&format!("{th}/TSMCoopPlayerID/PlayerIcon{}", k + 1), owner.is_some_and(|(o, _)| o == k));
            }
            let not_mine = owner.is_some_and(|(_, mine)| !mine);
            self.tower_ability_buttons(game, t, open_right, !not_mine, &mut out);
            // Geraldo's Shop and Corvus's Spells stand on the panel's map side too.
            if matches!(theme_id.as_str(), "Geraldo" | "Corvus")
                && let Some(n) = self.tsm.find_mut(&format!("{}/TSMActionButton", theme_path(&theme_id))) {
                    n.rt.pos.x = if open_right { -580.0 } else { 580.0 };
                }
            match self.tower_key.take().filter(|_| !not_mine) {
                Some(key @ (TowerKey::Special | TowerKey::Special2)) => {
                    let button = special_buttons(&theme_id, key == TowerKey::Special2)
                        .iter()
                        .map(|b| format!("{th}/{b}"))
                        .find(|p| self.tsm.active_node(p).is_some());
                    crate::uitree::set_key_press(button);
                }
                Some(TowerKey::MergeBeast) => {
                    if let Some(path) = (0..3).find(|&p| game.can_merge_button(t, p)) {
                        out.push(Action::MergeBeast(path));
                    }
                }
                // Aim at the Centered Path and pick its centre (the Ace's ActionButton).
                Some(TowerKey::CenteredPath) if theme_id == "MonkeyAce" && game.target_modes(t).contains(&TargetMode::Centered) => {
                    out.push(Action::Target(TargetMode::Centered));
                    out.push(Action::SetPoint);
                }
                _ => {}
            }
            // TSMThemeDefault.Selected (0x180b8f680): LocalizationManager.GetText(TowerModel.baseId), a
            // Paragon's too ("Wizard Monkey"; its own name is ParagonDetails' title).
            // A sub-tower has its own baseId (a Sentry, Geraldo's Shooty Turret), not its maker's.
            let sub_spec = tw.sub.as_ref().map(|s| s.spec.as_ref());
            let base_id = sub_spec.map_or(name.as_str(), |s| s.id.as_str());
            let display = self.menus.loc.get(base_id).cloned().unwrap_or_else(|| crate::spaced(base_id));
            self.tsm.set_text(&format!("{th}/TowerNameText"), &display);
            self.tsm.set_text(&format!("{th}/TowerNameText/Text"), &display);
            // Named Monkeys (TSMThemeDefault.UpdateName, VERIFIED-DECOMP 58.2 @0x180ee7a40): the banner
            // (namedMonkeyInput) shows the tower's name when its key has one, the pencil
            // (namedMonkeyButton, TSMButton "NameMonkey") when the player can rename it. Only a base
            // tower's named monkey ("<id>1", crate::named_monkeys) has a name to edit; another
            // co-op player's shows theirs, and in co-op nobody has the pencil (`can_edit`).
            {
                let hero = sub_spec.is_none() && game.hero_def(tw.def).is_some();
                let key = self.named.key(tw.id).filter(|k| sub_spec.is_none() && (hero || crate::named_monkeys::is_base_key(k, name, hero))).map(str::to_owned);
                // (A hero's banner shows its skin's name, with no pencil: real 58.2 pictures.)
                let shown = key.as_deref().map(|k| if hero { k.to_owned() } else { match self.named.other_owner {
                    None => crate::local_profile::monkey_name_at(&self.named.root, k, &display),
                    Some(slot) => self.named.player_names.get(&slot).and_then(|n| n.get(k).cloned()).unwrap_or_else(|| display.clone()),
                }});
                let banner = format!("{th}/TSMNamedMonkeysInput");
                self.tsm.set_active(&banner, shown.is_some());
                // The banner lies exactly over TowerNameText (same rect in every theme): a named
                // monkey's name takes the place of its tower name (INFERRED from the layout).
                self.tsm.set_active(&format!("{th}/TowerNameText"), shown.is_none());
                if let Some(shown) = &shown {
                    self.tsm.set_text(&format!("{banner}/Text"), shown);
                }
                let can_name = !hero && crate::named_monkeys::can_edit(key.as_deref(), self.named.other_owner, self.named.coop);
                self.tsm.set_active(&format!("{banner}/EditButton"), can_name);
                if can_name && self.tsm.clicked(&format!("{banner}/EditButton"))
                    && let (Some(k), Some(current)) = (key.as_deref(), shown.as_deref()) {
                        self.named.edit(k, current);
                    }
            }
            // TowerSelectionMenu.UpdatePopInfo: Damage, or Pops with the player's setting;
            // TSMThemeDefault.HideDamagePopsStatsCheck: neither for a tower that doesn't attack.
            let peaceful = game.tier(t).is_none_or(|x| x.attacks.is_empty());
            let stats = if self.tsm.find(&format!("{th}/TSMCounterContainer")).is_some() { "TSMCounterContainer" } else { "TSMPopInfoAll" };
            self.tsm.set_text(&format!("{th}/{stats}/Pops/PopText"), &tw.pops.to_string());
            self.tsm.set_text(&format!("{th}/{stats}/Damage/DamageText"), &tw.damage.to_string());
            self.tsm.set_active(&format!("{th}/{stats}/Pops"), !peaceful && self.show_pops);
            self.tsm.set_active(&format!("{th}/{stats}/Damage"), !peaceful && !self.show_pops);
            // TSMThemeDefault.UpdateFromSimInfo: the Cash Earnt row shows once the tower has earned any.
            self.tsm.set_active(&format!("{th}/{stats}/CashEarnt"), tw.cash_earned > 0.0);
            self.tsm.set_text(&format!("{th}/{stats}/CashEarnt/CashText"), &(tw.cash_earned.floor() as i64).to_string());
            // Towers whose attacks have a single Target*Model (Tack Shooter) can't change mode.
            let modes = game.target_modes(t);
            // SECTION: tower panel: targeting arrows, buttons of the theme
            let fixed = (modes.len() <= 1).then(|| modes.first().copied()).flatten();
            // A tower that only aims at a set point (Mortar) has the long "Set Target" button
            // instead of targeting arrows (TSMThemeMortarMonkey); the Dartling's "Locked" mode
            // adds the square one (TSMThemeSelectPointInput).
            let only_point = fixed == Some(TargetMode::Point);
            self.tsm.set_active(&format!("{th}/TargetType"), !modes.is_empty() && !only_point);
            let point_theme = POINT_THEMES.contains(&theme_id.as_str());
            if point_theme {
                // (Tech Bot Prime 0-0-x: the ambush bot's point, TechAmbushBotSpawner's custom input.)
                let spawner = game.tier(t).is_some_and(|x| x.ambush_spawner.is_some());
                self.tsm.set_active(&format!("{th}/TSMActionButton"), only_point || game.uses_point(t) || spawner || game.ambush_tech(t) && tw.target != TargetMode::NoAmbushPoints);
            }
            for b in ["ForwardsButton", "BackwardsButton"] {
                self.tsm.set_active(&format!("{th}/TargetType/{b}"), modes.len() > 1);
            }
            self.tsm.set_text(&format!("{th}/TargetType/Text"), &{
                let m = fixed.unwrap_or(tw.target);
                if let Some(lbl) = modes.iter().position(|&x| x == m).and_then(|i| game.tier(t)?.mod_targets.get(i)) {
                    self.menus.loc.get(lbl).cloned().unwrap_or_else(|| lbl.clone())
                } else {
                    target_mode_label(&self.menus.loc, m, tw.air.is_some())
                }
            });
            if point_theme && self.tsm.clicked(&format!("{th}/TSMActionButton")) {
                out.push(Action::SetPoint);
            }
            // Geraldo: the theme's action button is "ShopButton" (TSMThemeGeraldo.OnButtonPress,
            // VERIFIED-DECOMP @0x180b91720): it shows the shop (TowerSelectionMenu's secondary menu)
            // when hidden, else hides it.
            // Tech Bot Prime 0-3-0: TechBotTriggerToggle's AutoActivateButton / ManualActivateButton
            // (OnTsmThemeAction "AutoFire" / "ManualFire"); HYPOTHESIS P-TECHTOGGLEUI: the button for
            // the other mode shows.
            if theme_id.starts_with("TechBot") {
                let toggle = game.tier(t).is_some_and(|x| x.tech_toggle);
                let manual = tw.tech_manual; let stunned = game.stun_locks_buttons(t);
                self.tsm.set_active(&format!("{th}/AutoActivateButton"), toggle && manual);
                self.tsm.set_active(&format!("{th}/ManualActivateButton"), toggle && !manual);
                if toggle && !stunned && self.tsm.clicked(&format!("{th}/AutoActivateButton")) {
                    out.push(Action::TechManual(false));
                }
                if toggle && !stunned && self.tsm.clicked(&format!("{th}/ManualActivateButton")) {
                    out.push(Action::TechManual(true));
                }
            }
            // Banana Farmer Pro 0-2-0+: the theme's action button picks the farm to link
            // (BananaFarmerRegrowBananas' custom input); hidden without one.
            if theme_id == "BananaFarmer" {
                let regrow = game.tier(t).is_some_and(|x| x.regrow.is_some());
                self.tsm.set_active(&format!("{th}/ButtonLayout/TSMActionButton"), regrow);
                self.tsm.set_active(&format!("{th}/ButtonLayout/PowerProXpFillbar"), false);
                if regrow && self.tsm.clicked(&format!("{th}/ButtonLayout/TSMActionButton")) {
                    out.push(Action::RegrowPick);
                }
            }
            // SECTION: tower panel themes: Sniper's ammo, Monkey Ace, Monkey Sub
            // Sniper Monkey 040/050 (TSMThemeAmmoSwap.UpdateFromSimInfo @0x180b8c4b0):
            // AmmoSwapAbilityToggle shows with the toggle's sim info (P-ABILITYTOGGLE), its icon the ability in use: CashSwapIcon
            // with ToggeableAbilityBehavior's info off, else AmmoSwapIcon. HYPOTHESIS: the info of the tower's last one, Ammo Swap.
            if theme_id == "AmmoSwap" {
                let b = format!("{th}/AmmoSwapAbilityToggle");
                let can = !not_mine && game.can_toggle_ability(t);
                self.tsm.set_active(&b, can);
                self.tsm.set_sprite(&format!("{b}/Image"), Some(if tw.ability_swap { "AmmoSwapIcon" } else { "CashSwapIcon" }));
                if can && self.tsm.clicked(&b) {
                    out.push(Action::ToggleAbility);
                }
            }
            // Rosalia (TSMThemeRosalia.UpdateFromSimInfo, VERIFIED-DECOMP 58.2 @0x180eeafe0): the pursuit button of the other
            // state; Jump, shaded for 120 frames; from level 2 the weapon to switch to (left, the grenades, while the laser is
            // in use), shaded for 120 frames too. Only the owner's.
            if theme_id == "Rosalia"
                && let Some((pursuit, jump)) = game.rosalia_menu(t) {
                    let g = format!("{th}/ButtonGroup");
                    let shade = |n: &mut Node, fade: f32| {
                        n.active = fade > 0.0;
                        if let Some(i) = n.img.as_mut() {
                            i.fill_amount = fade;
                        }
                    };
                    for (b, on) in [("PursuitOnButton", true), ("PursuitOffButton", false)] {
                        let b = format!("{th}/{b}");
                        let shown = !not_mine && pursuit != on;
                        self.tsm.set_active(&b, shown);
                        if shown && self.tsm.clicked(&b) {
                            out.push(Action::Pursuit(on));
                        }
                    }
                    let b = format!("{g}/JumpButton");
                    self.tsm.set_active(&b, !not_mine);
                    self.tsm.set_interactable(&b, jump == 0.0);
                    if let Some(n) = self.tsm.find_mut(&format!("{b}/CooldownEffect")) {
                        shade(n, jump);
                    }
                    if !not_mine && jump == 0.0 && self.tsm.clicked(&b) {
                        out.push(Action::Jump);
                    }
                    let swap = game.has_weapon_swap(t);
                    let fade = if swap { game.weapon_swap_fade(t) } else { 0.0 };
                    if let Some(n) = self.tsm.find_mut(&format!("{g}/CooldownEffectHands")) {
                        shade(n, fade);
                    }
                    for (b, grenades) in [("LeftHandButton", true), ("RightHandButton", false)] {
                        let b = format!("{g}/{b}");
                        let shown = !not_mine && swap && tw.weapon_b != grenades;
                        self.tsm.set_active(&b, shown);
                        self.tsm.set_interactable(&b, fade == 0.0);
                        if shown && fade == 0.0 && self.tsm.clicked(&b) {
                            out.push(Action::SwapWeapon(grenades));
                        }
                    }
                }
            // The Pro Powers' Recharge (TSMThemeSuperMonkeyBeacon.UpdateFromSimInfo, VERIFIED-DECOMP 58.2 @0x180eec930: pressable
            // while charges are missing, hidden without any; TSMThemeEnergisingTotem's @0x180ee8c80: shown while rounds are). Its
            // price is Monkey Money, never spent here: 0.
            if matches!(theme_id.as_str(), "SuperMonkeyBeacon" | "EnergisingTotem") {
                let totem = theme_id == "EnergisingTotem";
                let b = format!("{th}/{}TSMActionButton", if totem { "" } else { "ButtonLayout/" });
                let can = game.recharge_menu(t).filter(|_| !not_mine);
                self.tsm.set_active(&b, can.is_some_and(|on| on || !totem));
                self.tsm.set_interactable(&b, can == Some(true));
                self.tsm.set_text(&format!("{b}/MmIcon/TextCount"), "0");
                self.tsm.set_active(&format!("{th}/ButtonLayout/PowerProXpFillbar"), false);
                if can == Some(true) && self.tsm.clicked(&b) {
                    out.push(Action::Recharge);
                }
            }
            // Bloonscrapper (TSMThemeBloonscrapper / x3x / Deposit): `actionButton` has
            // showOnlyIfTargetTypeActionable = 1, `CashInfo` tracks cash_earned, and unused scrap /
            // deposit counters stay hidden rather than displaying prefab placeholder `"9999999"` / `"999"`.
            if matches!(theme_id.as_str(), "Bloonscrapper" | "Bloonscrapperx3x" | "BloonscrapperDeposit") {
                // (PatrolPointsSettingModel's "Patrol Points" is actionable too: P-PATROL.)
                let point = game.takes_point(t);
                self.tsm.set_active(&format!("{th}/TSMActionButton"), point);
                if point && self.tsm.clicked(&format!("{th}/TSMActionButton")) {
                    out.push(Action::SetPoint);
                }
                let cash_path = format!("{th}/TSMPopInfoAll/CashAndScrapInfo/CashInfo");
                self.tsm.set_active(&cash_path, tw.cash_earned > 0.0);
                self.tsm.set_text(&format!("{cash_path}/CountText"), &(tw.cash_earned.floor() as i64).to_string());
                // The deposit button (BloonscrapperDeposit): its cost, and the scrap held.
                let deposit = game.scrap_deposit_amount(t);
                let scrap_path = format!("{th}/TSMPopInfoAll/CashAndScrapInfo/ScrapInfo");
                let scrap_mode = game.tier(t).is_some_and(|x| x.scrapper.as_ref().is_some_and(|m| m.scrap_mode));
                self.tsm.set_active(&scrap_path, scrap_mode);
                // "held/capacity" (the held bloons count too), in scrapTextColorOverfill from the
                // capacity on (TSMThemeBloonscrapper.UpdateFromSimInfo @0x180ee54c0).
                let (held, capacity) = game.scrap_count(t);
                self.tsm.set_text(&format!("{scrap_path}/CountText"), &format!("{held}/{capacity}"));
                let colour = if held < capacity { Color::new(1.0, 1.0, 1.0, 1.0) } else { Color::new(1.0, 0.365, 0.176, 1.0) };
                self.tsm.set_text_color(&format!("{scrap_path}/CountText"), colour);
                self.tsm.set_active(&format!("{th}/TSMPopInfoAll/CashAndScrapInfo"), scrap_mode || tw.cash_earned > 0.0);
                self.tsm.set_active(&format!("{th}/BankDeposit"), deposit.is_some());
                if let Some(v) = deposit {
                    self.tsm.set_text(&format!("{th}/BankDeposit/Cost/Text"), &money(v as f64));
                    if self.tsm.clicked(&format!("{th}/BankDeposit/BankDepositBtn")) {
                        out.push(Action::BankDeposit);
                    }
                }
            }
            // GeraldoShopContainer: while the shop is open its X stands where the Shop button was.
            const SHOP: &str = "Ratio/Scaler/TowerElements/GeraldoShopContainer";
            let shop_open = theme_id == "Geraldo" && self.geraldo.is_open();
            self.tsm.set_active(SHOP, shop_open);
            self.tsm.set_active(&format!("{SHOP}/CloseButtonContainer/CloseButtonAnimation/CloseButton"), shop_open);
            // TowerSelectionMenu.SelectTower @0x180edb520: a teammate's shop and spellbook don't open.
            if not_mine {
                self.geraldo.set_open(false);
                self.spellbook.set_open(false);
            }
            if theme_id == "Geraldo" {
                self.tsm.set_active(&format!("{th}/TSMActionButton"), !shop_open);
                if let Some(n) = self.tsm.find_mut(&format!("{SHOP}/CloseButtonContainer")) {
                    n.rt.pos.x = if open_right { -566.0 } else { 566.0 };
                }
                if shop_open {
                    if self.tsm.clicked(&format!("{SHOP}/CloseButtonContainer/CloseButtonAnimation/CloseButton")) {
                        self.geraldo.set_open(false);
                    }
                } else if !not_mine && self.tsm.clicked(&format!("{th}/TSMActionButton")) {
                    self.geraldo.set_open(true);
                }
            }
            // The camo priority toggle; HYPOTHESIS P-CAMOTICK: its cross shows while it's on.
            // Boomerang Monkey: TSMThemeAmbidextrousRangs.UpdateFromSimInfo (VERIFIED-DISASM
            // @0xb8bd20) makes the hand in use's button non-interactable and the other one
            // interactable; their Animation transition's disabled look is invisible, so only the
            // button to switch to shows (Left while throwing right-handed, the default).
            let left = format!("{th}/LeftHandButton");
            let right = format!("{th}/RightHandButton");
            if theme_id == "AmbidextrousRangs" {
                self.tsm.set_active(&left, !tw.flip);
                self.tsm.set_active(&right, tw.flip);
                self.tsm.set_img_gray(&format!("{left}/Icon"), false);
                self.tsm.set_img_gray(&format!("{right}/Icon"), false);
                if self.tsm.clicked(&left) {
                    out.push(Action::Hand(true));
                } else if self.tsm.clicked(&right) {
                    out.push(Action::Hand(false));
                }
            }
            // TSMThemeSmallUpgradeable.UpdateFromSimInfo (VERIFIED-DECOMP 58.2 @0x180eec030), the Dark
            // Dungeons statue: the name DarkDungeonsStatueName; GetTsmThemeInfo's level in
            // LevelIndicator; the button hidden at max, else interactable when canUpgrade and the
            // cash covers the cost, its text DarkDungeonsStatueLevelUp formatted with (level + 1,
            // cost as N0). OnButtonPress (@0x180eebf70) sends PerformTsmThemeAction (queued).
            if theme_id == "SmallUpgradeable"
                && let Some((level, can, max, cost)) = game.projectile_upgrade_info(t) {
                    if let Some(n) = self.menus.loc.get("DarkDungeonsStatueName").cloned() {
                        self.tsm.set_text(&format!("{th}/TowerNameText"), &n);
                    }
                    self.tsm.set_text(&format!("{th}/LevelIndicator/Text"), &level.to_string());
                    let b = format!("{th}/TSMActionButton");
                    self.tsm.set_active(&b, !max);
                    if !max {
                        let afford = can && cost as f64 <= game.cash && !not_mine;
                        self.tsm.set_interactable(&b, afford);
                        let n0 = money(cost as f64).trim_start_matches('$').to_string();
                        let text = self.menus.loc.get("DarkDungeonsStatueLevelUp").cloned().unwrap_or_else(|| "Level {0}\n${1}".into())
                            .replace("{0}", &(level + 1).to_string()).replace("{1}", &n0);
                        self.tsm.set_text(&format!("{b}/Text"), &text);
                        if afford && self.tsm.clicked(&b) {
                            out.push(Action::ThemeUpgrade);
                        }
                    }
                }
            // Monkey Ace: reverse (with its cooldown clock); the long button sets the centre of
            // Centered Path. Heli Pilot: the long button sets the Lock In Place point.
            if theme_id == "MonkeyAce" {
                let rev = format!("{th}/ButtonGroup/ReverseToggle");
                self.tsm.set_active(&format!("{th}/ButtonGroup/ParagonCarpetBombSelectMultiPoint"), false);
                self.tsm.set_active(&format!("{rev}/CooldownEffect"), !game.can_reverse(t));
                if self.tsm.clicked(&rev) && game.can_reverse(t) {
                    out.push(Action::Reverse);
                }
            }
            for (id, mode) in [("MonkeyAce", TargetMode::Centered), ("HeliPilot", TargetMode::Point)] {
                if theme_id == id {
                    let b = format!("{th}/TSMActionButton");
                    // (The Heli's Patrol Points too: P-HELIPATROL.)
                    let takes = tw.target == mode || (id == "HeliPilot" && game.takes_point(t));
                    self.tsm.set_active(&b, takes);
                    if takes && self.tsm.clicked(&b) {
                        out.push(Action::SetPoint);
                    }
                }
            }
            // Super Monkey with two arms (Robo Monkey...): a target row per hand instead of one.
            if theme_id == "SuperMonkey" {
                let hands = game.has_hands(t);
                let both = format!("{th}/BothHandsContainer");
                self.tsm.set_active(&both, hands);
                self.tsm.set_active(&format!("{th}/Text"), hands);
                // Made from a Dart Monkey by Geraldo's Worn Hero's Cape (its tiers are capped).
                self.tsm.set_active(&format!("{th}/TSMWornHeroCape"), tw.tier_cap < 5);
                if hands {
                    self.tsm.set_active(&format!("{th}/TargetType"), false);
                    self.tsm.set_text(&format!("{th}/Text"), &target_mode_label(&self.menus.loc, tw.target, false));
                    self.tsm.set_text(&format!("{both}/TSMTargetTypeLeftHand/Text"), &target_mode_label(&self.menus.loc, tw.left_target, false));
                    let r = format!("{both}/TSMTargetTypeRightHand");
                    let l = format!("{both}/TSMTargetTypeLeftHand");
                    if self.tsm.clicked(&format!("{r}/ForwardsButton")) {
                        out.push(Action::Target(game.cycle_target(t, false)));
                    } else if self.tsm.clicked(&format!("{r}/BackwardsButton")) {
                        out.push(Action::Target(game.cycle_target(t, true)));
                    } else if self.tsm.clicked(&format!("{l}/ForwardsButton")) {
                        out.push(Action::LeftTarget(game.cycle_left_target(t, false)));
                    } else if self.tsm.clicked(&format!("{l}/BackwardsButton")) {
                        out.push(Action::LeftTarget(game.cycle_left_target(t, true)));
                    }
                }
            }
            // Banana Farm: a bank's Collect (its balance) and Collect All (every bank's), and the
            // IMF Loan's debt.
            // (Monkey Knowledge's BankDeposits: the BananaFarmDeposit theme adds Deposit, its cost
            // BankDeposits.GetDepositAmount.)
            if theme_id == "BananaFarm" || theme_id == "BananaFarmDeposit" {
                let g = format!("{th}/BankButtonGroup");
                let bank = game.tier(t).is_some_and(|tr| tr.bank.is_some());
                self.tsm.set_active(&g, bank);
                let deposit = bank && game.tier(t).is_some_and(|tr| tr.bank.as_ref().is_some_and(|b| b.deposit.is_some()));
                self.tsm.set_active(&format!("{g}/BankDeposit"), deposit);
                if deposit {
                    self.tsm.set_text(&format!("{g}/BankDeposit/Cost/Text"), &money(game.bank_deposit_amount(t) as f64));
                    if self.tsm.clicked(&format!("{g}/BankDeposit/BankDepositBtn")) {
                        out.push(Action::BankDeposit);
                    }
                }
                if bank {
                    // (UnityToSimulation.GetTotalBankAmount: the local player's banks.)
                    let all: f64 = game.towers.iter().filter(|o| game.is_mine(o.id)).map(|o| o.bank as f64).sum();
                    self.tsm.set_text(&format!("{g}/BankCollect/Cost/Text"), &money((tw.bank as f64).floor()));
                    self.tsm.set_text(&format!("{g}/BankCollectAll/Cost/Text"), &money(all.floor()));
                    if self.tsm.clicked(&format!("{g}/BankCollect/BankCollectBtn")) {
                        out.push(Action::BankCollect(false));
                    } else if self.tsm.clicked(&format!("{g}/BankCollectAll/BankCollectAllBtn")) {
                        out.push(Action::BankCollect(true));
                    }
                }
                self.tsm.set_active(&format!("{th}/Debt"), game.debt > 0.0);
                self.tsm.set_text(&format!("{th}/Debt/Text"), &format!("-{}", money(game.debt.ceil())));
            }
            // Monkey Sub: submerge / surface, for tiers that can (SubmergeModel).
            let sub = format!("{th}/SubmergeButton");
            if theme_id == "MonkeySub" {
                let can = game.can_submerge(t);
                self.tsm.set_active(&sub, can);
                self.tsm.set_active(&format!("{sub}/SubmergeIcon"), !tw.submerged);
                self.tsm.set_active(&format!("{sub}/UnsubmergeIcon"), tw.submerged);
                if can && self.tsm.clicked(&sub) {
                    out.push(Action::Submerge);
                }
            }
            // Necromancer (UnpoppedArmy): the graveyard's stored RBE.
            if theme_id == "UnpoppedArmy" {
                let stored: f32 = tw.grave.iter().map(|g| g.1).sum();
                let c = format!("{th}/TSMCounterContainer");
                self.tsm.set_text(&format!("{c}/Graveyard/GraveyardText"), &format!("{}", stored.floor()));
                // TSMThemeUnpoppedArmy.Selected (VERIFIED-DISASM @0xbd2ae0): its targetTypeButton
                // (TSMButton "UnpoppedArmySetTarget", SelectPointInput) shows for the tower's
                // owner on every tier; it sets the spawn segment (Game::necro_select).
                let b = format!("{th}/ButtonGroup/TSMActionButton");
                self.tsm.set_active(&b, true);
                if self.tsm.clicked(&b) {
                    out.push(Action::SetPoint);
                }
            }
            // Magus Perfectus: TSMThemeMagusPerfectus.UpdateFromSimInfo (0x180b91fb0) by the graveyard's
            // state: Consuming shows DrainSetOn and the using bar; Draining DrainSetOff and the using
            // bar; Generating DrainSetOff and the draining bar; Exploding DrainSetOff and neither.
            // The sim info is MagusPerfectusGraveyardStateManager.GetTsmThemeInfo (VERIFIED-DECOMP
            // @0x180d36680): the counter is AvailableMana, the state graveyardManaState as 0
            // Consuming, 1 Generating, 2 Draining (3, before its first Process, sets no name).
            // HYPOTHESIS P-MAGUSFILL: both bars fill AvailableMana / maxManaStoredInGraveyard (the
            // decompile drops set_fillAmount's argument). STAND-IN: the drainingBeamCooldownFade
            // (after a player's switch, which isn't an action yet) never shows.
            if theme_id == "MagusPerfectus" {
                let (st, pool) = (tw.magus_state, tw.magus_pool);
                let max = game.tier(t).and_then(|x| x.magus.as_ref()).map_or(0, |m| m.max);
                let state = match st { 0 => "Consuming", 1 => "Generating", 2 => "Draining", _ => "" };
                // (drainingBeamSetOn, graveyardUseObject, graveyardDrainObject); drainingBeamSetOff is
                // the opposite of the first.
                let (on, using, draining) = match state {
                    "Consuming" => (true, true, false),
                    "Draining" => (false, true, false),
                    "Generating" => (false, false, true),
                    _ => (false, false, false),
                };
                let beam = format!("{th}/DrainingBeamToggleButton");
                self.tsm.set_active(&format!("{beam}/DrainSetOn"), on);
                self.tsm.set_active(&format!("{beam}/DrainSetOff"), !on);
                // (The cooldown's shade, emptying over the 60 frames; the button works when the game's does.)
                let shade = format!("{beam}/CooldownEffect");
                let left = 1.0 - (game.sim_elapsed.saturating_sub(tw.magus_toggled) as f32 / 60.0).min(1.0);
                self.tsm.set_active(&shade, left > 0.0);
                if let Some(i) = self.tsm.find_mut(&shade).and_then(|n| n.img.as_mut()) {
                    i.fill_amount = left;
                }
                if game.magus_can_toggle(t) && self.tsm.clicked(&beam) {
                    out.push(Action::ThemeUpgrade);
                }
                let bars = format!("{th}/GraveyardFillbars");
                self.tsm.set_active(&format!("{bars}/UsingObject"), using);
                self.tsm.set_active(&format!("{bars}/DrainingObject"), draining);
                let frac = if max > 0 { (pool / max as f32).clamp(0.0, 1.0) } else { 0.0 };
                for fill in ["UsingObject/UsingFill", "DrainingObject/DrainingFill"] {
                    if let Some(i) = self.tsm.find_mut(&format!("{bars}/{fill}")).and_then(|n| n.img.as_mut()) {
                        i.fill_amount = frac;
                    }
                }
                self.tsm.set_text(&format!("{th}/TSMCounterContainer/Graveyard/GraveyardText"), &(pool as i32).to_string());
            }
            // SECTION: tower panel: camo priority; Beast Handler's buttons
            // The camo priority toggle (some themes keep it in their button group): TSMThemeCamo and
            // the themes built on it show it only with "TargetCamo" sim info, which a
            // Target*PrioCamoModel gives.
            let camo = [format!("{th}/CamoTargetPriorityToggle"), format!("{th}/ButtonGroup/CamoTargetPriorityToggle")]
                .into_iter()
                .find(|p| self.tsm.find(p).is_some())
                .unwrap_or_default();
            // Desperado (TSMThemeDesperado.UpdateFromSimInfo, "TargetDesperado" sim info): its camo
            // toggle with TargetDesperado*Model.canPrioritiseCamo, the bounty hunter one with
            // canTargetMarked.
            let attacks = game.tier(t).map_or(&[][..], |x| &x.attacks[..]);
            // VERIFIED-DECOMP P-SCRAPNOCAMOBUTTON: TargetCamo.GetTsmThemeInfo (58.2 @0x1811103f0) gives no info with cantPrioritiseCamoOverride,
            // set on every Bloonscrapper's Target*PrioCamoModel, and TSMThemeBloonscrapper.UpdateFromSimInfo (@0x180ee54c0) then hides the button.
            let has_camo = if theme_id == "Desperado" { attacks.iter().any(|a| a.desperado_camo) } else { !theme_id.starts_with("Bloonscrapper") && attacks.iter().any(|a| a.prio_camo) };
            if theme_id == "Desperado" {
                let bounty = format!("{th}/BountyHunterToggle");
                // (P-BOUNTYHUNTER: TargetDesperado's info, canTargetMarked and prioritiseMarked.)
                let can = game.can_target_marked(t);
                self.tsm.set_active(&bounty, can);
                self.tsm.set_active(&format!("{bounty}/Tick"), can && tw.marked_prio);
                if can && self.tsm.clicked(&bounty) {
                    out.push(Action::MarkedPrio);
                }
            }
            // Mermonkey (TSMThemeSelectInputOrDefault.UpdateFromSimInfo, "SelectInputOrDefault" sim
            // info from TargetSelectedPointOrDefaultModel): Select Target shows while it uses its
            // default target, Select Default once a point is set.
            if theme_id == "MermonkeyTrance" || theme_id == "SelectPointOrDefault" {
                let default = tw.point.is_none();
                let input = format!("{th}/SelectTargetPosButton");
                let back = format!("{th}/SelectDefaultButton");
                self.tsm.set_active(&input, default);
                self.tsm.set_active(&back, !default);
                // (UpdateFromSimInfo @0x180b940a0: both buttons interactable once now - lastSwapAt
                // > 359 and not stunned; till then the
                // targetButtonCooldownFade shows, filled 1 - age / 360.)
                let age = game.point_swap_age(t);
                let ready = age > 359 && !game.stun_locks_buttons(t); // (P-STUNBUTTONS)
                self.tsm.set_active(&format!("{th}/CooldownEffect"), !ready);
                if let Some(i) = self.tsm.find_mut(&format!("{th}/CooldownEffect")).and_then(|n| n.img.as_mut()) {
                    i.fill_amount = if ready { 0.0 } else { (1.0 - age as f32 / 360.0).max(0.0) };
                }
                if !ready {
                } else if default && self.tsm.clicked(&input) {
                    out.push(Action::SetPoint);
                } else if !default && self.tsm.clicked(&back) {
                    out.push(Action::DefaultPoint);
                }
            }
            // Corvus (TSMThemeCorvus.UpdateFromSimInfo): UnityToSimulation.GetCorvusAvailableManaString,
            // "{0:N0}/{1:N0}" of the CorvusManager's mana (+0x60) and the literal 800 (VERIFIED-DECOMP
            // @0x181587b90; Game::corvus_mana).
            if theme_id == "Corvus" {
                self.tsm.set_text(&format!("{th}/TSMPopInfoAll/ManaCount/ManaText"), &format!("{}/800", game.corvus_mana(tw.id)));
                // Its "Spells" button (TSMButton "ShopButton"): the spellbook shown / hidden.
                if !not_mine && self.tsm.clicked(&format!("{th}/TSMActionButton")) {
                    let open = !self.spellbook.open;
                    self.spellbook.set_open(open);
                }
            }
            // Beast Handler (TSMThemeBeastHandler): a move button per leashed pet whose
            // BeastHandlerPetModel.canMove (Piranha, Microraptor; not the Gyrfalcon)
            // (UpdateMoveButtonVisibility, CanMovePet), and the select point button with the
            // tower's SelectPointInput. UpdateFromSimInfo (@0x180b8d9b0): a button is interactable
            // 120 frames after its last move; meanwhile its cooldownFade fills 1 - elapsed / 120.
            // Clicked, the pet's DeployInput (Game::move_pet) asks for a point.
            if theme_id == "BeastHandler" {
                let g = format!("{th}/ButtonGroup");
                for (slot, key) in [(0usize, "MoveButton"), (1, "MoveButtonSecond")] {
                    let state = game.pet_move_state(t, slot);
                    let b = format!("{g}/{key}");
                    self.tsm.set_active(&b, state.is_some());
                    // UpdateMoveButtonVisibility 58.2 @0x180ee4d50: the button's empty picture gets its beast's
                    // BeastHandlerPetModel.genericIcon (+0x78), one for each kind of beast at every tier.
                    let icon = game.tier(t).and_then(|x| x.pets.get(slot)).and_then(|p| match p.id.as_str() {
                        "Piranha" => Some("BhTargetIconFish"),
                        "Microraptor" => Some("BhTargetIconDino"),
                        "Gyrfalcon" => Some("BhTargetIconBird"),
                        _ => None,
                    });
                    self.tsm.set_sprite(&format!("{b}/Image"), icon);
                    let fill = state.unwrap_or(0.0);
                    self.tsm.set_active(&format!("{b}/CooldownEffect"), fill > 0.0);
                    if let Some(i) = self.tsm.find_mut(&format!("{b}/CooldownEffect")).and_then(|n| n.img.as_mut()) {
                        i.fill_amount = fill;
                    }
                    if state == Some(0.0) && self.tsm.clicked(&b) {
                        out.push(Action::MovePet(slot));
                    }
                }
                let select = format!("{g}/SelectPointButton");
                self.tsm.set_active(&select, game.uses_point(t));
                if game.uses_point(t) && self.tsm.clicked(&select) {
                    out.push(Action::SetPoint);
                }
            }
            // Skywarden (TSMThemeZephyrSense.UpdateFromSimInfo, "ZephyrStance" sim info): Long
            // Stance shows in Spread, Short Stance in Focus, for a tier with a stance.
            if theme_id == "ZephyrSense" {
                let stance = game.tier(t).is_some_and(|x| x.stance.is_some());
                let long = format!("{th}/LongStanceButton");
                let short = format!("{th}/ShortStanceButton");
                self.tsm.set_active(&long, stance && !tw.focus);
                self.tsm.set_active(&short, stance && tw.focus);
                // (UpdateFromSimInfo @0x180babc80: interactable once now - lastSwapAt > 359; the
                // targetButtonCooldownFade fills 1 - age / 360 till then.)
                let age = game.point_swap_age(t);
                let ready = age > 359 && !game.stun_locks_buttons(t); // (P-STUNBUTTONS)
                self.tsm.set_active(&format!("{th}/CooldownEffect"), stance && !ready);
                if let Some(i) = self.tsm.find_mut(&format!("{th}/CooldownEffect")).and_then(|n| n.img.as_mut()) {
                    i.fill_amount = if ready { 0.0 } else { (1.0 - age as f32 / 360.0).max(0.0) };
                }
                if stance && ready && (self.tsm.clicked(&long) || self.tsm.clicked(&short)) {
                    out.push(Action::Stance);
                }
                self.tsm.set_active(&format!("{th}/TSMActionButton"), game.uses_point(t));
                if game.uses_point(t) && self.tsm.clicked(&format!("{th}/TSMActionButton")) {
                    out.push(Action::SetPoint);
                }
            }
            if !camo.is_empty() {
                self.tsm.set_active(&camo, has_camo);
            }
            if has_camo && !camo.is_empty() {
                self.tsm.set_active(&format!("{camo}/Tick"), tw.camo_prio);
                if self.tsm.clicked(&camo) {
                    out.push(Action::CamoPrio);
                }
            }
            crate::uitree::set_key_press(None);
            // Portrait: the highest path's tier art (MonkeyPortraits/<tower>/<key>-<Tower>.png).
            let (p, &tier) = tw.tiers.iter().enumerate().max_by_key(|&(i, v)| (*v, std::cmp::Reverse(i))).unwrap();
            let mut key = [0u8; 3];
            key[p] = tier;
            let key = format!("{}{}{}", key[0], key[1], key[2]);
            // File names vary in case ("000-DartMonkey", "030-Dartmonkey").
            // Heroes: <Hero>Portrait, then the highest <Hero>PortraitLvl<N> reached (the levels
            // with art differ per hero: Quincy 3/7/10/20, Rosalia 2/5/7/13/20...).
            let hero_portrait = game.hero_def(tw.def).filter(|_| sub_spec.is_none()).map(|_| {
                let lvl = tw.tiers[0];
                (1..=lvl)
                    .rev()
                    .map(|l| format!("{name}PortraitLvl{l}"))
                    .find(|n| self.sprites.get(n).is_some())
                    .unwrap_or_else(|| format!("{name}Portrait"))
            });
            // Paragon portrait: the tower's one "Paragon-*" portrait (named after the Paragon,
            // sometimes misspelt: "Paragon-NauticSeigeCore").
            let paragon_portrait = tw.paragon.as_ref().zip(pdef.as_ref()).and_then(|(_, p)| {
                Some(p.portrait.clone()).filter(|s| !s.is_empty()).or_else(|| self.paragon_portraits.get(name.as_str()).cloned())
            });
            // TSMThemeDefault.TowerInfoChanged loads TowerModel.portrait; a few exported files are
            // named differently from it ("000-Wizard" is 000-WizardMonkey.png), so the guesses follow.
            let model_portrait = game.tier(t).map(|x| x.portrait.clone()).filter(|p| !p.is_empty());
            let god = game.tier(t).filter(|_| tw.sun_god).and_then(|x| x.sun_god_look.as_ref()).map(|l| l.portrait.clone()).filter(|p| !p.is_empty());
            let portrait = paragon_portrait
                .into_iter()
                .chain(god)
                .chain(model_portrait)
                .chain(hero_portrait)
                .chain([format!("{key}-{name}"), format!("{key}-{}{}", name.get(..1).unwrap_or(""), name.get(1..).unwrap_or("").to_lowercase())])
                .find(|n| self.sprites.get(n).is_some());
            if let Some(p) = &portrait { self.sprites.portrait_used(p); }
            self.tsm.set_sprite(&format!("{th}/MonkeyImage"), portrait.as_deref());
            // The portrait's frame follows the tower set (PortraitContainer<Set>), purple for a
            // Paragon.
            // (TowerModel.towerSet of the tier it is: a mod can put a Glue Gunner's copy among the Military ones.)
            let set = game.tier_of(tw).map(|t| t.set).filter(|&s| s != 0).or_else(|| game.shop.iter().find(|it| it.id == *name).map(|it| it.set)).unwrap_or(1);
            let frame = match (tw.paragon.is_some(), sub_spec.is_none() && game.hero_def(tw.def).is_some(), set) {
                (true, _, _) => "PortraitContainerParagon",
                (_, true, _) => "PortraitContainerHero",
                (_, _, 2) => "PortraitContainerMilitary",
                (_, _, 4) => "PortraitContainerMagic",
                (_, _, 8) => "PortraitContainerSupport",
                (_, _, 16) => "PortraitContainerHero",
                _ => "PortraitContainerPrimary",
            };
            // SECTION: tower panel: portrait, name, pops
            self.tsm.set_sprite(&format!("{th}/BackgroundImage"), Some(frame));
            self.tsm.set_active(&format!("{th}/MonkeyImage"), portrait.is_some());
            if let Some(n) = self.tsm.find_mut(&format!("{th}/MonkeyImage")).and_then(|n| n.img.as_mut()) {
                n.preserve = true;
            }

            // Heroes: the menu's HeroDetails panel (level badge, XP bar, this / next level
            // text, Unlock Next Level) replaces the three upgrade paths.
            // (TowerToSimulation.hero: a sub-tower of a hero isn't one, nor has it its level.)
            let hero = sub_spec.is_none() && game.hero_def(tw.def).is_some();
            // TowerSelectionMenu.UpdateTower (VERIFIED-DECOMP 58.2 @0x180edfb80): TowerModel.isSubTower
            // turns removeOnSubTower (SelectedTowerOptions) off and lifts the bottom of `scalar`
            // (Ratio/Scaler) by bottomScaleAmount (1024): a short panel with the sell row under it.
            let short = sub_spec.is_some_and(|s| s.is_sub);
            self.tsm.set_active(TSM_OPTS, !short);
            if let Some(n) = self.tsm.find_mut("Ratio/Scaler") {
                let cut = if short { 1024.0 } else { 0.0 };
                (n.rt.pos.y, n.rt.size.y) = (cut / 2.0, -cut);
            }
            // A Paragon: ParagonDetails (its portrait frame, icon, name, description, degree).
            let paragon = tw.paragon.as_ref().map(|p| p.0);
            self.tsm.set_active(&format!("{TSM_OPTS}/TowerDetails"), !hero && paragon.is_none());
            self.tsm.set_active(&format!("{TSM_OPTS}/HeroDetails"), hero);
            self.tsm.set_active(&format!("{TSM_OPTS}/ParagonDetails"), paragon.is_some());
            if let (Some(degree), Some(p)) = (paragon, pdef.as_ref()) {
                let pd = format!("{TSM_OPTS}/ParagonDetails");
                let title = self.menus.loc.get(&p.name).cloned().unwrap_or_else(|| p.name.clone());
                let desc = self.menus.description(&format!("{name} Paragon")).or_else(|| self.menus.description(&p.name)).unwrap_or("").to_string();
                let icon = Some(p.icon.clone()).filter(|i| !i.is_empty()).or_else(|| self.icon(&p.name, name, 0, 5)).or_else(|| self.icon(&title, name, 0, 5));
                self.tsm.set_sprite(&format!("{pd}/CurrentUpgrade/UpgradeImage"), icon.as_deref());
                if let Some(i) = self.tsm.find_mut(&format!("{pd}/CurrentUpgrade/UpgradeImage")).and_then(|n| n.img.as_mut()) {
                    i.preserve = true;
                }
                self.tsm.set_text(&format!("{pd}/CurrentUpgrade/UpgradeTitle"), &title);
                self.tsm.set_text(&format!("{pd}/CurrentUpgrade/UpgradeDescription"), &desc);
                self.tsm.set_text(&format!("{pd}/ParagonInfo/Degree/Count"), &degree.to_string());
            }
            if hero {
                let hd = format!("{TSM_OPTS}/HeroDetails");
                let tower = game.tower_defs[tw.def].0.clone();
                let level = tw.tiers[0] as usize;
                let (frac, next_cost) = match (game.hero_progress(t), game.next_upgrade(t, 0)) {
                    (Some((xp, need)), Some((_, c))) => ((xp / need.max(1.0)).clamp(0.0, 1.0), Some(c)),
                    _ => (1.0, None),
                };
                // TowerSelectionMenu.UpdateXpBar: HeroXpBar (a Filled image) at relativeXp / relativeXpForNextLevel.
                if let Some(bar) = self.tsm.find_mut(&format!("{hd}/CurrentUpgrade/UpgradeBar/Mask/Bar")).and_then(|n| n.img.as_mut()) {
                    bar.fill_amount = frac;
                }
                self.tsm.set_text(&format!("{hd}/CurrentUpgrade/UpgradeBar/Star/Text"), &level.to_string());
                // TowerSelectionMenu.UpdateCurrentLevel / UpdateNextLevel: "Level" N, and "Unlock Hero"
                // ("Unlock Level") N+1, or "Max Level Reached" with no description at the top level.
                let text = |k: &str| self.menus.loc.get(k).cloned().unwrap_or_else(|| k.to_string());
                self.tsm.set_text(&format!("{hd}/CurrentUpgrade/UpgradeTitle"), &format!("{} {level}", text("Level")));
                let cur_desc = self.menus.description(&format!("{tower} Level {level}")).unwrap_or("").to_string();
                self.tsm.set_text(&format!("{hd}/CurrentUpgrade/UpgradeDescription"), &cur_desc);
                let has_next = next_cost.is_some();
                self.tsm.set_active(&format!("{hd}/NextUpgrade"), true);
                let (next_title, next_desc) = if has_next {
                    (format!("{} {}", text("Unlock Hero"), level + 1),
                     self.menus.description(&format!("{tower} Level {}", level + 1)).unwrap_or("").to_string())
                } else {
                    (text("Max Level Reached"), String::new())
                };
                self.tsm.set_text(&format!("{hd}/NextUpgrade/UpgradeTitle"), &next_title);
                self.tsm.set_text(&format!("{hd}/NextUpgrade/UpgradeDescription"), &next_desc);
                // Hero boosters are a store item.
                self.tsm.set_active(&format!("{hd}/Buttons/HeroBoosterButton"), false);
                self.tsm.set_active(&format!("{hd}/Buttons/UnlockNextLevel"), has_next);
                if let Some(c) = next_cost {
                    self.tsm.set_text(&format!("{hd}/Buttons/UnlockNextLevel/Cost"), &money(c));
                    // UpdateUnlockCost (VERIFIED-DECOMP 58.2 @0x180ee0830): the button is interactable with the cash for it and on
                    // one's own hero only; its text keeps its material.
                    let can = !not_mine && game.cash >= c;
                    self.tsm.set_interactable(&format!("{hd}/Buttons/UnlockNextLevel"), can);
                    if can && self.tsm.clicked(&format!("{hd}/Buttons/UnlockNextLevel")) {
                        out.push(Action::Upgrade(0));
                    }
                }
            }
            // SECTION: tower panel: upgrade paths, their prices and locks
            let mut owned_names: [Option<String>; 3] = [None, None, None];
            let mut first_names: [Option<String>; 3] = Default::default();
            for path in 0..3 {
                if hero || paragon.is_some() {
                    break;
                }
                let u = format!("{TSM_OPTS}/TowerDetails/UpgradeObject_{}", path + 1);
                let cur = tw.tiers[path] as usize;
                let tt = game.tower_tiers[tw.def].as_ref();
                let name_at = |tier: usize| tt.and_then(|tt| tt.upgrades.iter().find(|u| u.path == path && u.tier == tier)).map(|u| u.name.clone());
                let owned_up = if cur > 0 { tt.and_then(|tt| tt.upgrades.iter().find(|u| u.path == path && u.tier == cur - 1)) } else { None };
                let owned = owned_up.map(|u| u.name.clone());
                let tower = game.tower_defs[tw.def].0.clone();
                let tier_five_icon = (cur >= 5 && tt.is_some_and(|tt| tt.extended_path_cap(path) > 5))
                    .then(|| tt.and_then(|tt| tt.upgrades.iter().find(|u| u.path == path && u.tier == 4))
                        .and_then(|u| u.icon.clone().or_else(|| self.icon(&u.name, &tower, path, 4))))
                    .flatten();
                let owned_icon = owned_up.and_then(|u| u.icon.clone()).or_else(|| owned.as_deref().and_then(|n| self.icon(n, &tower, path, cur.saturating_sub(1))))
                    .or_else(|| if cur > 5 { tier_five_icon.clone() } else { None });
                self.tsm.set_active(&format!("{u}/PreviousUpgrade/UpgradeImage"), owned.is_some());
                self.tsm.set_active(&format!("{u}/PreviousUpgrade/UpgradeName"), owned.is_some());
                self.tsm.set_active(&format!("{u}/PreviousUpgrade/NotUpgradedText"), owned.is_none());
                self.tsm.set_sprite(&format!("{u}/PreviousUpgrade/UpgradeImage"), owned_icon.as_deref());
                // Upgrade icons aren't square; keep their shape like the game.
                if let Some(i) = self.tsm.find_mut(&format!("{u}/PreviousUpgrade/UpgradeImage")).and_then(|n| n.img.as_mut()) {
                    i.preserve = true;
                }
                let owned_label = owned.as_deref().map(|n| self.menus.loc.get(n).cloned().unwrap_or_else(|| n.to_string())).unwrap_or_default();
                self.tsm.set_text(&format!("{u}/PreviousUpgrade/UpgradeName"), &owned_label);
                // CurrentUpgrade.UpdateVisuals: the cost line reads "Owned" under a bought upgrade
                // (hidden with none, and on the Beast Handler, whose beast power shows there).
                self.tsm.set_active(&format!("{u}/PreviousUpgrade/Cost"), owned.is_some() && tower != "BeastHandler");
                let owned_text = self.menus.loc.get("Owned").cloned().unwrap_or_else(|| "Owned".into());
                self.tsm.set_text(&format!("{u}/PreviousUpgrade/Cost"), &owned_text);
                // An owned upgrade isn't a button: no press animation or highlight.
                if let Some(node) = self.tsm.find_mut(&format!("{u}/PreviousUpgrade")) {
                    node.clear_button();
                }
                // Press on an owned upgrade starts the hold; letting go or sliding off ends it.
                let over = owned.is_some() && self.tsm.rect(&format!("{u}/PreviousUpgrade")).is_some_and(|r| r.contains(mouse_position().into()));
                if over && is_mouse_button_pressed(MouseButton::Left) && self.current_popup.is_none() {
                    self.current_hover = Some((path, get_time()));
                } else if self.current_hover.is_some_and(|(p, _)| p == path) && (!over || !is_mouse_button_down(MouseButton::Left)) {
                    self.current_hover = None;
                }
                owned_names[path] = owned.clone();
                first_names[path] = name_at(0);

                let next = game.next_upgrade(t, path);
                // (A teammate's tower: CanUpgradeTower is false for anyone but its owner.)
                let afford = !not_mine && next.as_ref().is_some_and(|(_, c)| game.cash >= *c);
                // UpgradeButton.UpdateSpecialLockUI (@0x180b9bca0): an upgrade a behaviour blocks
                // shows its blockId's image (MonkeyVillageRequirement: "Requires Banana Farm") on the
                // inactive background, with no name, cost, icon or locked text.
                let block = game.upgrade_block_id(t, path);
                // Only an unused path that can't be started is "Path Closed"; a started path that
                // the crosspath rule caps (2-3-0's top path) shows "Max Upgrades", as in the game.
                let is_paragon = next.is_some() && game.next_is_paragon(t, path);
                let maxed = block.is_none() && (is_paragon || (cur > 0 && next.is_none()));
                let n = format!("{u}/NextUpgrade");
                self.tsm.set_active(&n, maxed || next.is_some());
                self.tsm.set_active(&format!("{u}/ClosedPath"), !maxed && next.is_none());
                self.tsm.set_active(&format!("{n}/UpgradeIcon"), next.is_some());
                self.tsm.set_active(&format!("{n}/UpgradeName"), next.is_some());
                self.tsm.set_active(&format!("{n}/Cost"), next.is_some());
                self.tsm.set_active(&format!("{n}/LockedText"), maxed);
                let max_upgrades = self.menus.loc.get("Max Upgrades").map(String::as_str).unwrap_or("Max Upgrades");
                self.tsm.set_text(&format!("{n}/LockedText"), max_upgrades);
                self.tsm.set_active(&format!("{n}/MonkeyVillageRequirement"), block == Some("MonkeyVillageRequirement"));
                if block.is_some() {
                    self.tsm.set_active(&n, true);
                    self.tsm.set_active(&format!("{u}/ClosedPath"), false);
                }
                // UpgradeButton.GetUpgradeStatus -> CheckDcLocked (@0x180b99790): a Custom match's
                // blocked tier is UpgradeStatus.DcLocked; UpdateVisuals (@0x180ef3210) clears the
                // upgrade icon, shows restrictedIcon and lockedText "UpgradeRestricted".
                let dc_locked = block.is_none() && !is_paragon && game.challenge_path_locked(t, path);
                self.tsm.set_active(&format!("{n}/RestrictedIcon"), dc_locked);
                if dc_locked {
                    self.tsm.set_active(&n, true);
                    self.tsm.set_active(&format!("{u}/ClosedPath"), false);
                    for p in ["UpgradeIcon", "UpgradeName", "Cost"] {
                        self.tsm.set_active(&format!("{n}/{p}"), false);
                    }
                    self.tsm.set_active(&format!("{n}/LockedText"), true);
                    let restricted = self.menus.loc.get("UpgradeRestricted").map(String::as_str).unwrap_or("Upgrade Restricted");
                    self.tsm.set_text(&format!("{n}/LockedText"), restricted);
                }
                if let Some((nm, c)) = next.as_ref().filter(|_| !dc_locked) {
                    // Paragon icons are named after the Paragon ("Apex Plasma Master").
                    let paragon_icon = pdef.as_ref().filter(|p| p.name == *nm && !p.icon.is_empty()).map(|p| p.icon.clone());
                    let next_up_icon = tt.and_then(|tt| tt.upgrades.iter().find(|u| u.path == path && u.tier == cur)).and_then(|u| u.icon.clone());
                    let icon = paragon_icon.or(next_up_icon).or_else(|| self.icon(nm, &tower, path, cur)).or_else(|| self.menus.loc.get(nm).and_then(|l| self.icon(l, &tower, path, cur)))
                        .or_else(|| if !is_paragon { tier_five_icon.clone() } else { None });
                    self.tsm.set_sprite(&format!("{n}/UpgradeIcon"), icon.as_deref());
                    if let Some(i) = self.tsm.find_mut(&format!("{n}/UpgradeIcon")).and_then(|n| n.img.as_mut()) {
                        i.preserve = true;
                    }
                    let label = self.menus.loc.get(nm).cloned().unwrap_or_else(|| nm.clone());
                    self.tsm.set_text(&format!("{n}/UpgradeName"), &label);
                    self.tsm.set_text(&format!("{n}/Cost"), &money(*c));
                }
                // UpgradeButton: lockedMaterial (OutlineBrown) + the locked arrow sprite when the
                // upgrade can't be bought, unlockedMaterial (OutlineGreen) otherwise.
                let unlocked = afford && !maxed;
                // The Paragon (a tier-5 path's next upgrade): ParagonArrowBtn with the purple
                // UpgradeNameParagon / CostParagon texts.
                self.tsm.set_active(&format!("{n}/UpgradeNameParagon"), is_paragon);
                self.tsm.set_active(&format!("{n}/CostParagon"), is_paragon);
                if is_paragon {
                    self.tsm.set_active(&format!("{n}/UpgradeName"), false);
                    self.tsm.set_active(&format!("{n}/Cost"), false);
                    self.tsm.set_active(&format!("{n}/LockedText"), false);
                    if let Some((nm, c)) = &next {
                        let label = self.menus.loc.get(nm).cloned().unwrap_or_else(|| nm.clone());
                        self.tsm.set_text(&format!("{n}/UpgradeNameParagon"), &label);
                        self.tsm.set_text(&format!("{n}/CostParagon"), &money(*c));
                    }
                }
                let arrow = match (is_paragon, unlocked) {
                    (true, _) => "ParagonArrowBtn",
                    (false, true) => "GreenArrowBtn",
                    (false, false) => "GreenArrowBtnLocked",
                };
                self.tsm.set_sprite(&n, Some(arrow));
                let style = if unlocked { &self.green } else { &self.brown };
                // (LockedText, "Max Upgrades", keeps its own OutlineBlue: real 58.2 pictures.)
                for p in ["UpgradeName", "Cost"] {
                    if let Some(t) = self.tsm.find_mut(&format!("{n}/{p}")).and_then(|x| x.txt.as_mut()) {
                        t.style = style.clone();
                    }
                }
                // UpgradeObject.SetTier @0x180ab5620: past what the crosspath (CheckBlockedPath
                // @0x180ef4780) or the rules still allow, a slot is TierObject.Inactive: faint.
                let reach = game.mod_reach(t, path).unwrap_or_else(|| reachable_tier(tw.tiers, path)).max(cur).min((game.challenge_max_tier(tw.def, path) as usize).max(cur));
                for k in 1..=5 {
                    let tier = format!("{u}/TierIndicators/Tier {k}");
                    self.tsm.set_active(&format!("{tier}/TierOn"), k <= cur);
                    self.tsm.set_active(&format!("{tier}/TierOff"), k > cur && k <= reach);
                    self.tsm.set_active(&format!("{tier}/Restricted"), k > reach);
                }
                if afford && self.tsm.clicked(&n) {
                    out.push(Action::Upgrade(path));
                }
            }
            // SECTION: tower panel: sell, statistics
            let sell = game.sale_value(t);
            self.tsm.set_text("Ratio/Scaler/TowerElements/SelectedTowerWorth/SellTxt", &money(sell));
            // UpdateTower @0x180edfb80: Sell greyed for a teammate's tower; UpdateTargetType @0x180ee7e70 and
            // the themes' UpdateFromSimInfo: their arrows, action and toggle buttons hidden.
            const SELL: &str = "Ratio/Scaler/TowerElements/SelectedTowerWorth/Sell";
            // (And for one that can't be sold: blockSelling, CHIMPS. P-SELLGREY.)
            let no_sale = not_mine || game.sell_blocked(t);
            self.tsm.set_interactable(SELL, !no_sale);
            self.tsm.set_img_gray(SELL, no_sale);
            if self.tsm.clicked(SELL) && !no_sale {
                out.push(Action::Sell);
            }
            if not_mine && !theme_id.is_empty()
                && let Some(n) = self.tsm.find_mut(&th) {
                    let mut hidden = Vec::new();
                    hide_owner_buttons(n, &mut Vec::new(), &mut hidden);
                    self.tsm_hidden = (th.clone(), hidden);
                }
            if self.tsm.clicked(&format!("{th}/TargetType/ForwardsButton")) {
                out.push(Action::Target(game.cycle_target(t, false)));
            }
            if self.tsm.clicked(&format!("{th}/TargetType/BackwardsButton")) {
                out.push(Action::Target(game.cycle_target(t, true)));
            }
            if self.tsm.clicked(&format!("{th}/CloseButton")) {
                out.push(Action::Close);
            }
            if self.tsm.clicked(&format!("{th}/InfoToggleButton")) {
                self.info_open = !self.info_open;
            }
            // The upgrades button: heroes only (TSMThemeDefault.UpdateFromSimInfo @0x180ee76b0).
            let levels = format!("{th}/UpgradeToggleButton");
            self.tsm.set_active(&levels, hero && self.menus.hero_in_game.available());
            if hero && self.tsm.clicked(&levels) {
                out.push(Action::HeroLevels(tw.id));
            }
            // Our input (DEVIATIONS.md; the game shows it on hover): held for BaseUpgrade's 0.2 s,
            // that path's UpgradeInfoPopup shows the owned upgrade (forCurrent) until the mouse is
            // released.
            if self.current_popup.is_some() && !is_mouse_button_down(MouseButton::Left) {
                self.current_popup = None;
            }
            if let Some((p, began)) = self.current_hover
                && get_time() - began >= 0.2 { self.current_popup = Some((t, p)); self.current_hover = None; }
            if self.current_popup.is_some_and(|(pt, p)| pt != t || owned_names[p].is_none()) {
                self.current_popup = None;
            }
            let popup = self.current_popup.map(|(_, p)| p);
            self.tsm.set_active(INFO, self.info_open || popup.is_some());
            if self.info_open || popup.is_some() {
                // InfoPanel sits beside the menu, on the map side.
                if let Some(p) = self.tsm.find_mut(INFO) {
                    // (SlideInFromRight / SlideInFromLeft: InfoPanel's anchoredPosition.x.)
                    p.rt.pos.x = if open_right { -1112.0 } else { 1112.0 };
                }
                // (TowerSelectionMenu.prefab advancedStatsData: each row's name key and icon.)
                let sell = game.sale_value(t);
                let rows: [(&str, &str, String); ADV_STATS] = [
                    ("DamageIcon", "Damage", tw.damage.to_string()),
                    ("PopIcon", "Pops", tw.pops.to_string()),
                    ("StartRoundIconSmall", "RoundPlaced", tw.placed_round.to_string()),
                    ("CoinIcon", "CurrentValue", money(sell)),
                    ("CoinLoseIcon", "CashSpent", money(game.cash_spent_on(t))),
                    ("CoinGainIcon", "CashEarnt", money(tw.cash_earned.floor())),
                    ("LivesIcon", "LivesGained", format!("{}", tw.lives_gained.floor())),
                ];
                for (i, (icon, key, value)) in rows.iter().enumerate() {
                    let stat = format!("{INFO}/AdvancedStats/Anim/Viewport/Content/Stat{i}");
                    let label = self.menus.loc.get(*key).cloned().unwrap_or_else(|| crate::spaced(key));
                    self.tsm.set_sprite(&format!("{stat}/Icon"), Some(icon));
                    self.tsm.set_text(&format!("{stat}/Name"), &label);
                    self.tsm.set_text(&format!("{stat}/Count"), value);
                    // SetAdvStatsToggleMethods: Damage and Pops have the eye button, lit for the
                    // one the panel shows.
                    let eye = i < 2 && !peaceful;
                    self.tsm.set_active(&format!("{stat}/VisibilityButton"), eye);
                    if eye {
                        let on = (i == 1) == self.show_pops;
                        self.tsm.set_active(&format!("{stat}/VisibilityButton/On"), on);
                        self.tsm.set_active(&format!("{stat}/VisibilityButton/Off"), !on);
                        if self.tsm.clicked(&format!("{stat}/VisibilityButton")) && !on {
                            self.show_pops = i == 1;
                            out.push(Action::ShowPops(self.show_pops));
                        }
                    }
                }
                // ScrollRect's vertical scrollbar auto-hides while the content fits the viewport
                // (all seven stats do).
                let anim = format!("{INFO}/AdvancedStats/Anim");
                let fits = match (self.tsm.find(&format!("{anim}/Viewport/Content")), self.tsm.find(&format!("{anim}/Viewport"))) {
                    (Some(c), Some(v)) => c.unclipped_screen.h <= v.screen.h + 0.5,
                    _ => true,
                };
                self.tsm.set_active(&format!("{anim}/Scrollbar"), !fits);
                for path in 0..3 {
                    let row = format!("{INFO}/Upgrade_{}/InfoContainer/NextUpgrade", path + 1);
                    // All three paths at once: the next upgrade (a Paragon's text is under
                    // "{name} Paragon"); a path with none left describes the upgrade it has, or
                    // its first if a closed path has none.
                    let subject = game.next_upgrade(t, path).map(|(nm, _)| nm)
                        .or_else(|| owned_names[path].clone()).or_else(|| first_names[path].clone());
                    let desc = subject.as_deref().and_then(|nm| {
                        self.menus.description(nm).or_else(|| self.menus.description(&format!("{nm} Paragon"))).map(str::to_string)
                    });
                    self.tsm.set_active(&row, desc.is_some());
                    if let (Some(nm), Some(d)) = (subject, desc) {
                        let title = self.menus.loc.get(&nm).cloned().unwrap_or(nm);
                        self.tsm.set_text(&format!("{row}/Title"), &title);
                        self.tsm.set_text(&format!("{row}/Description"), &d);
                    }
                }
                // Each row's MergeBtnContainer (UpgradeObject.UpdateSpecialButtons @0x180b9e6d0:
                // active for the owner's Beast Handler when CanBeastHandlerMergeBeast for the path's
                // beast); its MergeButton is TowerSelectionMenu.BeastHandlerMergeButton
                // (@0x180b801e0): the merge input for that beast's leash slot.
                for path in 0..3 {
                    let c = format!("{INFO}/Upgrade_{}/MergeBtnContainer", path + 1);
                    let on = (self.info_open || popup == Some(path)) && game.can_merge_button(t, path);
                    self.tsm.set_active(&c, on);
                    if on && self.tsm.clicked(&format!("{c}/MergeButton")) {
                        out.push(Action::MergeBeast(path));
                    }
                }
                if let Some(path) = popup {
                    // Only the hovered row when the panel itself isn't open.
                    if !self.info_open {
                        self.tsm.set_active(&format!("{INFO}/AdvancedStats"), false);
                        for other in (0..3).filter(|&o| o != path) {
                            self.tsm.set_active(&format!("{INFO}/Upgrade_{}/InfoContainer/NextUpgrade", other + 1), false);
                        }
                    }
                    let row = format!("{INFO}/Upgrade_{}/InfoContainer/NextUpgrade", path + 1);
                    let nm = owned_names[path].clone().unwrap_or_default();
                    let d = self.menus.description(&nm).unwrap_or("").to_string();
                    self.tsm.set_active(&row, true);
                    let title = self.menus.loc.get(&nm).cloned().unwrap_or(nm);
                    self.tsm.set_text(&format!("{row}/Title"), &title);
                    self.tsm.set_text(&format!("{row}/Description"), &d);
                } else if self.info_open {
                    self.tsm.set_active(&format!("{INFO}/AdvancedStats"), true);
                }
            }
        }
        // SECTION: mods' panel, start button, IMF Loan's debt, co-op
        let _ = auto_start;

        self.mod_ui.sync(game, selected, game.mod_view_slot());
        crate::uitree::block_input(self.mod_ui.modal());
        let mut ctx = Ctx { sprites: &mut self.sprites, fonts: &self.fonts, scale: s, canvas_h: canvas.y, clip: None };
        if self.tsm.active {
            draw_tree(&mut self.tsm, map, &mut ctx);
        }
        draw_tree(&mut self.left, map, &mut ctx);
        draw_tree(&mut self.right, map, &mut ctx);
        // (A mod's round bosses, not a boss event: the bar steps down and away from an open tower panel, which moves the
        // round or the cash under it.)
        let mut bar = map;
        if game.boss_event().is_none() && self.tsm.active {
            bar.min.x += if self.right.rt.pos.x < -26.0 { -200.0 } else { 200.0 }; // (the round moved: the panel is on the right)
            bar.min.y -= 110.0; // (canvas units, y up)
        }
        self.boss.draw(game, placing.is_some(), bar, &mut ctx);
        draw_tree(&mut self.shop, full, &mut ctx);
        self.draw_geraldo(game, selected, canvas.y, s, &mut out);
        self.draw_spellbook(game, selected, canvas.y, s, &mut out);
        // BloonMenu.ShowHideExternal listens to placement-blocking UI, not TSM side.
        crate::uitree::block_input(self.mod_ui.modal());
        self.draw_sandbox(game, full, canvas.y, s, placing.is_some(), &mut out);
        // (InGame's order of its canvases: BlackBars after the tower panel, shop and bloon menu, before the Powers and boss ones.)
        self.draw_black_bars(&l, |b| b != "BlackBarL");
        self.draw_powers(game, full, canvas.y, s, l.bottom, &mut out);
        self.mod_ui.set_tray_open(tray && self.powers.tray_area.is_some());
        {
            let mut ctx = Ctx { sprites: &mut self.sprites, fonts: &self.fonts, scale: s, canvas_h: canvas.y, clip: None };
            self.helper.draw(full, &mut ctx);
        }
        let side = ability_row(tw.map(|_| open_right), tw.and_then(|(t, _)| game.tier(t)).map_or(0, |x| x.abilities.len()));
        if !self.review {self.draw_abilities(game, side, &mut out);}
        // (Over the abilities slid away to the left.)
        self.draw_black_bars(&l, |b| b == "BlackBarL");
        self.temple_towers(game.towers.iter().map(|t| t.id));
        self.draw_temple(full, canvas.y, s, &mut out);
        self.draw_set_value(full, canvas.y, s, &mut out);
        // The Named Monkey's SetNamePopup over everything (modal: other HUD actions this frame are
        // dropped). OK names the key in the profile (InGame.OnSetNamedMonkeyName ->
        // ProfileModel.SetMonkeyName) and tells the co-op room.
        if self.named.editing() {
            out.clear();
            if let Some((key, name)) = self.named.draw_popup(&self.menus.loc, &mut self.sprites, &self.fonts, full, canvas.y, s) {
                crate::local_profile::set_monkey_name(&self.named.root, &key, &name);
                // The profile's Named Monkeys list shows it next time.
                crate::frontend::account_preview::refresh_local(&self.named.root);
                out.push(Action::MonkeyName(key, name));
            }
        }
        // IMF Loan: what's still owed, in red under the cash.
        if game.debt > 0.0
            && let Some(r) = self.left.rect(&format!("{lg}/CashGroup/Cash")) {
                self.fonts.draw("Btd6FontTitleSDF", &TextBox { gradient: None,
                    text: &format!("-{}", money(game.debt.ceil())),
                    rect: Rect::new(r.x, r.bottom(), r.w, r.h * 0.7),
                    size: r.h * 0.55,
                    color: Color::from_rgba(255, 70, 60, 255),
                    h_align: 1,
                    v_align: 512,
                    style: &self.green,
                    bold: false,
                    spacing: 0.0,
                });
            }
        // The selected removeable's RemovablePanel over the HUD (its Background tints the whole UIRect).
        {
            // Recordings popup_1_sale_*: the place is the obstacle's, not the tap's.
            let want = self.removeable.map(|(cost, afford, p)| {
                crate::removable_panel::Shown { cost, afford, at: map.min + map.size * ui_share(p), rounds: self.removeable_rounds }
            });
            // costTxt: the localized Removeable.textKey, by default "Removable Cost" ("Remove for
            // ${0}"; High Finance's "Build Map Object" = "Build for ${0}"), the cost as N0.
            let cost = want.map(|w| w.cost).or(self.removable_panel.cost()).map(|c| money(c as f64)).unwrap_or_default();
            let label = self.menus.loc.get(&self.removeable_text)
                .map(|t| t.replace("${0}", &cost).replace("{0}", cost.trim_start_matches('$')))
                .unwrap_or_else(|| format!("Remove for {cost}"));
            let label = self.gizmo_text.clone().unwrap_or(label);
            let (left, reward, _) = want.map_or(self.removable_panel.rounds(), |w| w.rounds).unwrap_or_default();
            let text = |k: &str, or: &str| self.menus.loc.get(k).cloned().unwrap_or_else(|| or.to_owned());
            let rounds = text("RemovesInXRounds", "Removes in {0} Rounds").replace("{0}", &left.to_string());
            let earns = format!("{} {}", text("Earns", "Earns:"), money(reward as f64));
            let mut ctx = Ctx { sprites: &mut self.sprites, fonts: &self.fonts, scale: s, canvas_h: canvas.y, clip: None };
            match self.removable_panel.draw(want, &label, (&rounds, &earns), full, &mut ctx) {
                Some(crate::removable_panel::Press::Confirm) => out.push(Action::SellRemoveable),
                Some(crate::removable_panel::Press::Cancel) => out.push(Action::CancelRemoveable),
                None => {}
            }
        }
        self.draw_mod_ui(game,selected,full,canvas.y,s,&mut out);
        // The mode's start popup over everything (modal: the game is paused under it).
        if self.mode_popup.is_open() {
            out.clear();
            let mut ctx = Ctx { sprites: &mut self.sprites, fonts: &self.fonts, scale: s, canvas_h: canvas.y, clip: None };
            match self.mode_popup.draw(full, &mut ctx) {
                Some(crate::mode_popup::Answer::StartRounds) => out.push(Action::StartRounds),
                Some(crate::mode_popup::Answer::CoopOk) => out.push(Action::CoopAreaHint),
                Some(crate::mode_popup::Answer::Ok) | None => {}
            }
        }
        out
    }
}

/// The point is over an image of this active node or its active children: InfoPanel's
/// AdvancedStats and upgrade rows sit outside the panel's own rect.
fn drawn_over(n: &crate::uitree::Node, p: Vec2) -> bool {
    n.active && ((n.img.is_some() && n.screen.contains(p)) || n.children.iter().any(|c| drawn_over(c, p)))
}

/// Review Map, VERIFIED-DECOMP (InGame.set_ReviewMapMode 58.2 @0x180de7df0, co-op too: for each PlayerContext): nothing of the shop is
/// hidden. The purchases lock (TowerPurchaseButton.GetLockedState @0x180e44820 gives 1, so SetUnavailable: grey tiles without a price),
/// upgradesButton isn't interactable, nor the Powers button, which gets its strikethrough (RightMenu.SetPowersInteractable
/// @0x180e34460), nor Go (playBtnDisabled: GoFastForwardToggle.Update @0x180ebd5e0). ShopMenu.ShowHideSummaryScreenPanel @0x180e3b0a0
/// shows ReviewMapReturn, the last child of the shop: its panel at the lower right lies over Powers, bloons and Go.
fn review_shop(shop: &mut crate::uitree::Node, root: &str, review: bool, powers_off: bool) {
    shop.set_active(&format!("{root}/PowersButton/Strikethrough"), powers_off || review);
    shop.set_interactable(&format!("{root}/PowersButton"), !(powers_off || review));
    for b in ["UpgradeTreeButton", "FastFoward-Go"] {
        shop.set_interactable(&format!("{root}/{b}"), !review);
    }
    shop.set_active(&format!("{root}/ReviewMapReturn"), review);
}

#[cfg(test)]
mod review_shop_tests {
    use crate::uitree::Node;

    #[test]
    fn review_map_keeps_the_shop_and_shows_the_return_panel() {
        let part = |name: &str, active: bool, children: Vec<serde_json::Value>| serde_json::json!({"name": name, "active": active, "comps": [], "children": children});
        let names = ["UITowers", "TowerSelected", "PowersButton", "ToggleBloons", "UpgradeTreeButton", "FastFoward-Go"];
        let mut parts: Vec<_> = names.iter().map(|n| part(n, true, if *n == "PowersButton" { vec![part("Strikethrough", false, vec![])] } else { vec![] })).collect();
        parts.push(part("ReviewMapReturn", false, vec![]));
        let mut shop = Node::from_json(&part("RightPanel", true, vec![part("Shop", true, parts)]));
        let on = |n: &Node, p: &str| n.find(&format!("Shop/{p}")).unwrap().active;
        for (review, chimps) in [(false, false), (true, false), (false, false), (true, true), (false, true)] {
            super::review_shop(&mut shop, "Shop", review, chimps);
            assert!(names.iter().all(|n| on(&shop, n)), "nothing hidden");
            assert_eq!(on(&shop, "ReviewMapReturn"), review);
            assert_eq!(on(&shop, "PowersButton/Strikethrough"), review || chimps);
        }
    }
}

#[cfg(test)]
mod ability_row_tests {
    use super::ability_row;

    #[test]
    fn the_bar_makes_room_for_a_menu_on_the_left() {
        assert_eq!([ability_row(None, 2), ability_row(Some(true), 2), ability_row(Some(false), 0), ability_row(Some(false), 2)],
            [(0, 0), (2, 1), (1, 1), (1, 3)]);
    }
}

#[cfg(test)]
mod shop_tap_tests {
    #[test]
    fn a_teammates_tower_menu_hides_its_buttons_and_gives_them_back() {
        let part = |name: &str, button: bool, children: serde_json::Value| serde_json::json!({"name": name, "active": true,
            "comps": if button { serde_json::json!([{"type": "Button", "enabled": true}]) } else { serde_json::json!([]) }, "children": children});
        let none = serde_json::json!([]);
        let mut theme = crate::uitree::Node::from_json(&part("Theme", false, serde_json::json!([
            part("CloseButton", true, none.clone()),
            part("TargetType", false, serde_json::json!([part("Text", false, none.clone()), part("ForwardsButton", true, none.clone())])),
            part("TSMActionButton", true, none.clone())])));
        let mut hidden = Vec::new();
        super::hide_owner_buttons(&mut theme, &mut Vec::new(), &mut hidden);
        let on = |n: &crate::uitree::Node, p: &str| n.find(p).is_some_and(|c| c.active);
        assert!(on(&theme, "CloseButton") && on(&theme, "TargetType/Text"));
        assert!(!on(&theme, "TargetType/ForwardsButton") && !on(&theme, "TSMActionButton"));
        super::show_again(&mut theme, &hidden);
        assert!(on(&theme, "TargetType/ForwardsButton") && on(&theme, "TSMActionButton"));
    }

    use super::ShopTap;
    #[test]
    fn same_tile_double_tap_opens_once_and_drag_or_scroll_cancels(){
        let mut taps=ShopTap::default();
        assert!(!taps.tap(7,1.0));assert!(taps.tap(7,1.2));
        assert!(!taps.tap(7,1.25),"a third tap starts a new pair");
        taps.cancel();assert!(!taps.tap(7,1.3));
        assert!(!taps.tap(8,1.35),"switching tiles is not a double-click");
        assert!(!taps.tap(8,2.0),"slow taps only select");
        assert!(taps.tap(8,2.1));
    }
}

/// The shop picture of a mod's squad (game/squads.rs): one each of the three kinds it has most of, made
/// from their own shop icons. None: no squad, or an icon isn't there.
/// InGame.GetUIFromWorld (58.2 @0x180dd3540, its clamp on): a point on the ground as a share of the map's rectangle, the world
/// being 300 by 232, kept between 0.2 and 0.8 across, 0.2 and 0.9 up.
pub(crate) fn ui_share(p: [f32; 2]) -> Vec2 {
    vec2((p[0] / 300.0 + 0.5).clamp(0.2, 0.8), (p[1] / 232.0 + 0.5).clamp(0.2, 0.9))
}

fn squad_picture(sprites: &mut Sprites, game: &Game, id: &str) -> Option<String> {
    let def = game.tower_defs.iter().position(|d| d.0 == id)?;
    let squad = game.tower_tiers[def].as_ref()?.squad.as_ref()?;
    let mut kinds: Vec<&str> = Vec::new();
    for e in squad.roster.iter().rev().filter(|e| e.at([0; 3]).0 > 0) {
        let icon = game.tower_defs.iter().find(|d| d.0 == e.tower).map(|d| d.1.icon.as_str()).filter(|i| !i.is_empty())?;
        if !kinds.contains(&icon) { kinds.push(icon); }
    }
    let n = kinds.len();
    if n == 0 { return None; }
    let name = format!("squad/{id}");
    let parts: Vec<(String, [f32; 3])> = [(2, [150.0, 92.0, 172.0]), (1, [216.0, 200.0, 176.0]), (0, [86.0, 200.0, 176.0])]
        .into_iter().filter(|p: &(usize, [f32; 3])| p.0 < n).map(|(k, at)| (kinds[k].to_owned(), at)).collect();
    sprites.compose(&name, &parts).then_some(name)
}
