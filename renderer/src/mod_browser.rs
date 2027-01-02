//! Native menu widgets for the client's content and event-script catalogue.
use crate::{modding::{self,Catalog,SandboxRules,SandboxSettings,Overrides},uitree::Node};
use macroquad::prelude::*;
use std::{collections::HashSet,path::{Path,PathBuf}};
// (58.0 dropped CreateChallengeIcon from MainMenuUiAtlas; its blueprint-and-pen
// EditChallengeIcon, the same round home-button art, is in 57.4 and 58.0.)
const MODS_BUTTON_SPRITE:&str="MainMenuUiAtlas/EditChallengeIcon";
const BASE:&str="Canvas/JukeboxScreen";
/// How long "Successfully updated!" shows over the mod page's button (its TimedInfoPopup).
const UPDATED_FOR:std::time::Duration=std::time::Duration::from_secs(2);
/// A Mod Manager row's newer version (mod_updates.rs): an NK download's, or a catalogue mod's.
enum NewerOf{Nk(crate::mod_updates::NkNewer),Catalog(crate::mod_catalog::CatalogMod)}
const LIST:&str="Canvas/JukeboxScreen/AvailableTracks/Scroll/Container/Content";
const DETAILS:&str="Canvas/JukeboxScreen/Playlist/Scroll/Container/Content";
/// A Mod Manager row's gear: the game's settings button (the Custom Rules editor's mod gear).
const GEAR_SPRITE:&str="SettingsBtn";
const FOOTER:&str="Canvas/JukeboxScreen/TrackPlayer";
// The screen's design (canvas units around the canvas centre, y up), which `fit_scale` scales to
// the canvas: the panel (JukeboxBg), a header row (Open Mods Folder, the title, Reload Mods), the
// list and details panes side by side, and a status strip under them.
const PANEL:Vec2=Vec2::new(3900.0,2150.0);
const HEADER_Y:f32=975.0;
const PANES_TOP:f32=860.0;
const PANE_H:f32=1785.0;
const LIST_PANE:(f32,f32)=(-1900.0,-300.0);
const DETAILS_PANE:(f32,f32)=(-250.0,1900.0);
const FOOTER_Y:f32=-1000.0;
/// A pane's title strip, the gap between a pane's scroll view and its edges.
const TITLE_H:f32=125.0;
const SCROLL_INSET:f32=30.0;
/// The list's search box over its three section tabs.
const TOOLBAR_H:f32=245.0;
/// List rows and the details' blocks (the scroll views' widths less a margin).
const ROW_W:f32=LIST_PANE.1-LIST_PANE.0-2.0*SCROLL_INSET-20.0;
/// 58.0's Mod Manager sub-header blue (ModManagerUI.prefab: Panel/SubHeader).
const MM_SUBHEADER:Color=Color::new(0.0702,0.3671,0.6302,1.0);
/// The Mod Manager's own list order (`.mod_order.json` in the mods folder: card keys, top first).
const ORDER_FILE:&str=".mod_order.json";
/// The Content Browser's cards drawn at this scale, so a page's two rows fit without scrolling.
const CB_SCALE:f32=0.9;
const DW:f32=DETAILS_PANE.1-DETAILS_PANE.0-2.0*SCROLL_INSET-80.0;
/// Canvas kept clear above the panel (the CommonPanel's back button) and at the other edges.
const TOP_RESERVE:f32=290.0;
const EDGE:f32=50.0;
/// Screen units per design unit for a canvas (canvas units): the panel as large as fits.
pub(super) fn fit_scale(canvas:Vec2)->f32{
    ((canvas.x-2.0*EDGE)/PANEL.x).min((canvas.y-TOP_RESERVE-EDGE)/PANEL.y).max(0.1)
}
/// A screen's root grafted into BASE, itself inside the safe area: the root's own insets (25 left,
/// right and below) would count twice.
fn unsafe_area(root:&mut Node){root.rt.size+=vec2(50.0,25.0);root.rt.pos.y-=12.5;}
/// A page arrow that leads nowhere stays, greyed (its Button not interactable: the real screen's colours).
fn page_arrow(node:&mut Node,path:&str,on:bool){
    let Some(n)=node.find_mut(path) else{return};
    n.active=true;n.alpha=if on{1.0}else{0.7};
    if let Some(i)=n.find_mut("Image").and_then(|i|i.img.as_mut()){i.tint=if on{WHITE}else{Color::new(0.784,0.784,0.784,1.0)};}
}
/// The game's "Page {0} of {1}".
fn page_x_of_y(page:usize,pages:usize)->String{
    crate::uitree::game_text("PageXofY").unwrap_or_else(||"Page {0} of {1}".into()).replace("{0}",&page.to_string()).replace("{1}",&pages.to_string())
}

/// Lines `text` takes wrapped at `per_line` characters (words kept whole).
fn wrapped_lines(text:&str,per_line:usize)->usize{
    text.split('\n').map(|para|{
        let (mut lines,mut len)=(1usize,0usize);
        for word in para.split_whitespace(){
            let n=word.chars().map(|c|if matches!(c,'\u{1100}'..='\u{11ff}'|'\u{2e80}'..='\u{d7ff}'|'\u{ff00}'..='\u{ff60}'){2}else{1}).sum::<usize>();
            if len==0{len=n;}else if len+1+n<=per_line{len+=1+n;}else{lines+=1;len=n;}
            while len>per_line{lines+=1;len-=per_line;}
        }
        lines
    }).sum::<usize>().max(1)
}
/// A box tall enough for `text` at `size` in `width` (body font glyphs average under half the
/// size across; lines 1.3 sizes apart), with the box's text also shrinking to fit if not.
fn text_height(text:&str,width:f32,size:f32)->f32{
    let text=&*crate::lang::display(text);
    let per_line=((width/(size*0.5)).floor() as usize).max(8);
    wrapped_lines(text,per_line) as f32*size*1.3+24.0
}
const MUTED:Color=Color::new(0.91,0.96,1.0,1.0);
const GOOD:Color=WHITE;
const BAD:Color=Color::new(1.0,0.69,0.36,1.0);
#[derive(Clone)]
struct Card {key:String,id:Option<String>,name:String,version:String,description:String,error:Option<String>,rules:SandboxRules,settings:SandboxSettings,changes:usize,#[allow(dead_code)] missing:bool,icon:Option<PathBuf>,
    /// The author, page accent colour and gallery images (manifest; files checked as the icon).
    author:String,accent:Option<String>,gallery:Vec<PathBuf>,
    /// Made in RustTD6's Mod Editor: its package file (Edit Mod opens it there).
    created:Option<PathBuf>,
    /// A BTD6-format mod (imported from a Mod Editor package: BTD6's saves, a community download
    /// or RustTD6's own editor), listed under Mod Manager; the rest are RustTD6 mods.
    btd6:bool,
    /// Downloaded from the community list by this code (Remove deletes the download).
    community:Option<String>,
    /// A community download the import hasn't reached yet.
    pending:bool,
    /// Its Icon Studio icon (community downloads; mod_icon.rs draws it).
    studio:Option<crate::mod_icon::Icon>,
    /// Mod shaders: its `about` (shader_guard: on unless the player turns them off).
    shaders:Option<String>,
    /// Its shader problems the Mods screen can tell before a match (`mod_shaders::static_problems`).
    shader_problems:Vec<String>,
    /// Mod API 2: its key and mouse claims (`mod_input`).
    input:Option<crate::mod_input::Decl>}
impl Card{
    fn blank(key:String,name:String)->Self{
        Card{key,id:None,name,version:String::new(),description:String::new(),error:None,rules:Default::default(),settings:Default::default(),changes:0,missing:false,icon:None,
            author:String::new(),accent:None,gallery:Vec::new(),created:None,btd6:false,community:None,pending:false,studio:None,shaders:None,shader_problems:Vec::new(),input:None}
    }
    /// Its shader problems: the last match load's, else what the Mods screen can check itself.
    fn shader_problems(&self)->Vec<String>{
        let last=self.id.as_deref().map(crate::mod_shaders::problems).unwrap_or_default();
        if last.is_empty(){self.shader_problems.clone()}else{last}
    }
    /// Can't be switched on (and isn't): greyed with its reason.
    fn blocked(&self)->bool{self.id.is_none()||self.error.is_some()}
}
/// "Works only partly in RustTD6. ..." of an imported mod's description, when it has it.
fn partly(description:&str)->Option<&str>{
    description.strip_prefix("Works only partly in RustTD6.")?;
    Some(description.split(" Made with BTD6's Mod Editor;").next().unwrap_or(description))
}
/// The code of a community download, from the source path the import recorded.
fn community_code(source:&Path)->Option<String>{
    let parent=source.parent().and_then(Path::file_name)?;
    if parent.to_string_lossy()!=crate::community_mods::FOLDER{return None;}
    let stem=source.file_stem()?.to_string_lossy().into_owned();
    (stem.len()==crate::community_mods::CODE_LEN).then_some(stem)
}
/// A game script's field in a prefab dump (the first component of type `script`): what the
/// uitree doesn't keep, like ContentBrowser.createBtnIconSprites.
fn script_field(path:&Path,script:&str,field:&str)->Option<serde_json::Value>{
    fn find(n:&serde_json::Value,script:&str,field:&str)->Option<serde_json::Value>{
        if let Some(c)=n["comps"].as_array().and_then(|cs|cs.iter().find(|c|c["type"]==script)){return c.get(field).cloned();}
        n["children"].as_array()?.iter().find_map(|c|find(c,script,field))
    }
    find(&serde_json::from_slice(&std::fs::read(path).ok()?).ok()?,script,field)
}
/// The package an imported mod came from (official_mods.py's `.btd6_official.json` marker).
fn import_source(dir:&Path)->Option<PathBuf>{
    let marker:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join(".btd6_official.json")).ok()?).ok()?;
    Some(PathBuf::from(marker["source"].as_str()?))
}
/// The Mod Manager's play-blocked text (ModItemViewModel.PlayBlockReason): "ModNeedsNewerGame"
/// when the package needs capabilities this game lacks (PackageCapabilities.CanUse), else
/// "ThisModHasErrorsAndCannot" (English.xml). The mod's own page says why in plain words.
fn play_block_reason(card:&Card)->&'static str{
    let why=card.error.as_deref().unwrap_or_default().to_lowercase();
    if why.contains("newer btd6")||why.contains("newer version of the game"){"This mod needs a newer version of the game."}
    else{"This mod has errors and cannot play."}
}
/// The Content Browser's mod page node (under `{BASE}/ContentBrowser`).
const MOD_PAGE:&str="ModPage";
/// 58.0's mod page (ModPackageView.prefab) as the Content Browser shows a published mod someone
/// else made (CreationHubService.ShowPublishedModAsync over the browser): its Mod Info panel
/// (PlayModeStuff), no editing, sharing, versions, report, stats, accolades, permissions or
/// owner actions (Delete / Duplicate / Export / Import), and Add / Remove (BindBrowserActions).
/// Preview (the content viewer), Play and the like / favourite toggles need the game's editor
/// session or an NK account and are left out.
fn mod_page(root:&Path)->Option<Node>{
    let mut mp=Node::load(&root.join("ui/prefabs/ModPackageView.json"))?;
    for p in ["Background/TopInfo/ReportButton","Background/TopInfo/EditModNameIcon","Content/AccoladeDisplayButtons","Content/VersionHistoryBtn",
              "Content/SubmissionStates","Content/CreateModeStuff","Content/SecondaryActionsLeft","Content/SecondaryActionsRight","Content/StatsPopup",
              "Content/ModImage/Permissions","Content/ModImage/DownloadsGroup","Content/ModImage/Thumbnail/EditThumbnail",
              "Content/DescriptionColumn/ModDescription/EditDescriptionIcon","Content/DescriptionColumn/ModDescription/DoneDescriptionIcon",
              "Content/ButtonGroup/PreviewContentBtn","Content/ButtonGroup/EditBtn","Content/ButtonGroup/PlayBtn","Content/ButtonGroup/PickBtn",
              "Content/ButtonGroup/ModEnabledToggle","Content/ButtonGroup/RestoreBtn","Content/ButtonGroup/SandboxBtn"]{
        mp.set_active(&format!("Panel/{p}"),false);
    }
    mp.set_active("ModReportConfirmPopup",false);
    mp.set_active("Panel/Content/PlayModeStuff",true);
    let info="Panel/Content/PlayModeStuff/PlayerContentInfo";
    // (No avatars, follows, likes, favourites or stats offline; the copy button, not the phones'
    // share buttons.)
    for p in ["AuthorGroup/CustomBanner","AuthorGroup/LoadingStatsSpinner","AuthorGroup/AvatarFrameOld","AuthorGroup/AvatarFrame","AuthorGroup/AvatarImg",
              "AuthorGroup/VerifiedUser","AuthorGroup/OpenPlayerStatsBtn","AuthorGroup/NameStarGroup/FollowingImg","LikeGroup/Available",
              "LikeGroup/LikeToggle/Background/Checkmark","FavouriteToggle","OverallStats","OldVersionPanel","VersionHistoryBtn",
              "CodeAndCopy/Tick","CodeAndCopy/SocialShareBtn/IosShareImg","CodeAndCopy/SocialShareBtn/AndroidShareImg"]{
        mp.set_active(&format!("{info}/{p}"),false);
    }
    // (A page over the browser: its dark backdrop.)
    mp.set_active("BrowserBackdrop",true);
    // (The thumbnail is its AspectRatioFitter's, FitInParent 1.72 inside ModImage.)
    if let Some(img)=mp.find_mut("Panel/Content/ModImage/Thumbnail/Icon").and_then(|n|n.img.as_mut()){img.preserve=true;}
    if let Some(l)=mp.find_mut("Panel/Content/ModContent/ModContentPreview/ContentLayout"){
        for c in &mut l.children{c.name="Template".into();c.active=false;}
        l.children.truncate(1);
    }
    mp.set_text("Panel/Content/ButtonGroup/AddBtn/Text","Add");
    mp.name=MOD_PAGE.into();mp.active=false;
    Some(mp)
}
/// The Content Browser's challenge rules node (under `{BASE}/ContentBrowser`).
const CHAL_RULES:&str="ChallengeRules";
/// The two insets of the mod page's info panel, behind the likes and the share code.
fn set_info_insets(node:&mut Node,info:&str,shown:bool){
    if let Some(panel)=node.find_mut(&format!("{info}/Panel")){
        for bg in panel.children.iter_mut().filter(|c|c.name=="Bg"){bg.active=shown;}
    }
}
/// BTD6's ChallengeRulesScreen (ChallengeRulesUI) as the rules of a community challenge opened
/// from the Content Browser: its click blocker as the backdrop, no jewel bar or relics (no
/// odysseys / boss relics here), plus the challenge card's Play button (ChallengePanel.playBtn)
/// at the bottom right and a line for the challenge's mode, map, counts and code.
fn rules_page(root:&Path,card:&Node)->Option<Node>{
    let scene=Node::load(&root.join("ui/prefabs/ChallengeRulesUI.json"))?;
    let mut rules=scene.find("Canvas/ChallengeRulesScreen")?.clone();
    rules.common=None;
    for p in ["JewelBar","Content/RelicPopupInfo","Content/RelicPopupPoint","Content/RightPanel/RelicsScroll"]{rules.set_active(p,false);}
    let mut play=card.find("PlayButton")?.clone();
    play.name="PlayChallenge".into();play.active=true;
    for (p,on) in [("ContinueBtn",false),("ReplayBtn",false),("PlayBtn",true),("LoadingIcon",false)]{play.set_active(p,on);}
    play.rt.amin=vec2(1.0,0.0);play.rt.amax=vec2(1.0,0.0);play.rt.pivot=vec2(1.0,0.0);play.rt.pos=vec2(-90.0,90.0);play.rt.scale=Vec2::splat(1.6);
    if let Some(l)=play.find_mut("LoadingIcon"){l.spin_rate= -270.0;}
    let mut info=card.find("Background/ChalNameTxt")?.clone();
    info.name="ChallengeInfo".into();info.active=true;info.children.clear();
    info.rt.amin=vec2(0.0,0.0);info.rt.amax=vec2(1.0,0.0);info.rt.pivot=vec2(0.0,0.0);info.rt.pos=vec2(120.0,70.0);info.rt.size=vec2(-900.0,150.0);info.rt.scale=Vec2::ONE;
    if let Some(t)=&mut info.txt{t.text=String::new();t.auto=true;t.max=48.0;t.min=26.0;t.wrap=true;}
    let content=rules.find_mut("Content")?;
    // (ChallengeEditorPlay has both: the saved game's Continue, and Play for a new one.)
    let mut cont=play.clone();
    cont.name="ContinueChallenge".into();cont.active=false;cont.rt.pos.x-=play.rt.size.x*1.6+60.0;
    for (p,on) in [("ContinueBtn",true),("PlayBtn",false)]{cont.set_active(p,on);}
    // (The line has a strip of its own under the two lists.)
    for p in ["ModifiersScroll","RightPanel"]{if let Some(n)=content.find_mut(p){n.rt.pos.y+=90.0;n.rt.size.y-=180.0;}}
    content.children.push(info);content.children.push(play);content.children.push(cont);
    rules.name=CHAL_RULES.into();rules.active=false;
    Some(rules)
}
/// ui/mapset.json: each map's id and its map select sprite (MapDetails).
/// Whether the card's challenge answer is kept (its win rate is then known).
fn cached_known(root:&Path,code:&str)->bool{crate::community_index::cached(&crate::community_index::challenge_folder(root),code).is_some()}
fn map_sprites(root:&Path)->Vec<(String,Option<String>)>{
    std::fs::read(root.join("ui/mapset.json")).ok().and_then(|b|serde_json::from_slice::<Vec<serde_json::Value>>(&b).ok()).unwrap_or_default().into_iter()
        .filter_map(|r|Some((r["id"].as_str()?.to_owned(),r["sprite"].as_str().map(str::to_owned)))).collect()
}
/// The Open Data body as the rules screen reads it: "not set" start values (below 0; lives,
/// max lives and max towers at 0) left out, so they show as Default / Unlimited.
fn rules_view(body:&serde_json::Value)->serde_json::Value{
    let mut v=body.clone();
    for (key,zero) in [("startingCash",false),("lives",true),("maxLives",true),("startRound",true),("endRound",true),("maxTowers",true)]{
        if v[key].as_i64().is_some_and(|n|n<0||(zero&&n==0)){v[key]=serde_json::Value::Null;}
    }
    // (Multipliers below 0 are "not set": the game's default, no modifier row.)
    for key in ["removeableCostMultiplier","abilityCooldownReductionMultiplier"]{
        if v[key].as_f64().is_some_and(|x|x<0.0){v[key]=serde_json::Value::Null;}
    }
    v
}
/// The notice pip's popup (ModItemView.ShowPlayBlockReason -> PopupScreen.ShowOkPopup(reason)):
/// no title, so Popup.SetTitle hides the banner; the reason and OK.
fn show_blocked(node:&mut Node,card:&Card){
    node.set_active(&format!("{BASE}/BlockedPopup/AnimatedObject/Layout/Banner"),false);
    node.set_text(&format!("{BASE}/BlockedPopup/AnimatedObject/Layout/Body"),play_block_reason(card));
    node.set_active(&format!("{BASE}/BlockedPopup"),true);
}
/// The Creator Hub's node (under `{BASE}`) and its rail rows (CreationKind order in the scene).
const HUB:&str="CreatorHub";
const HUB_ROWS:[&str;4]=["Mods","Challenges","Odyssey","Maps"];
/// CreatorHubText.Ago: how long ago a draft was saved (TimeUtil.OnlineTime minus the date) in
/// the form AgeKey picks: 0 a draft cell's, 1 a rail row's "Last edited", 2 the Continue header.
/// Under an hour, under 24 hours, under 2 / 7 / 14 / 31 / 61 days, else months of 30 days.
fn hub_ago(secs:u64,form:usize)->String{
    const KEYS:[[&str;8];3]=[
        ["Just now","{0}h ago","Yesterday","{0} days ago","Last Week","{0} weeks ago","Last Month","{0} months ago"],
        ["Last edited just now","Last edited {0}h ago","Last edited yesterday","Last edited {0} days ago","Last edited last week",
         "Last edited {0} weeks ago","Last edited last month","Last edited {0} months ago"],
        ["CONTINUE - LAST EDITED just now","CONTINUE - LAST EDITED {0}h ago","CONTINUE - LAST EDITED yesterday","CONTINUE - LAST EDITED {0} days ago",
         "CONTINUE - LAST EDITED last week","CONTINUE - LAST EDITED {0} weeks ago","CONTINUE - LAST EDITED last month","CONTINUE - LAST EDITED {0} months ago"]];
    let hours=secs as f64/3600.0;let days=hours/24.0;
    let (kind,n)=if hours<1.0{(0,0.0)}else if hours<24.0{(1,hours)}else if days<2.0{(2,0.0)}else if days<7.0{(3,days)}
        else if days<14.0{(4,0.0)}else if days<31.0{(5,days/7.0)}else if days<61.0{(6,0.0)}else{(7,days/30.0)};
    KEYS[form.min(2)][kind].replace("{0}",&(n as i64).to_string())
}
/// CreatorHubText.Drafts ("None" / "1 draft" / "{0} drafts") and Assets ("1 asset" / "{0} assets").
fn hub_drafts_text(n:usize)->String{match n{0=>"None".into(),1=>"1 draft".into(),n=>format!("{n} drafts")}}
fn hub_assets_text(n:usize)->String{if n==1{"1 asset".into()}else{format!("{n} assets")}}
/// The mods made in RustTD6's Mod Editor (its packages in mods_btd6_created), the last saved
/// first: (file, name, version, entities changed, seconds since saved).
fn hub_drafts(root:&Path)->Vec<(PathBuf,String,u32,usize,u64)>{
    let now=std::time::SystemTime::now();
    let mut out:Vec<_>=std::fs::read_dir(crate::mod_package::created_dir(root)).into_iter().flatten().flatten().map(|e|e.path())
        .filter(|p|p.extension().is_some_and(|x|x=="json"))
        .filter_map(|p|{
            let d=crate::mod_package::Draft::load(&p)?;
            let age=std::fs::metadata(&p).and_then(|m|m.modified()).ok().and_then(|t|now.duration_since(t).ok()).map_or(0,|d|d.as_secs());
            Some((p,d.name.clone(),d.version,d.edited().len(),age))
        }).collect();
    out.sort_by(|a,b|a.4.cmp(&b.4).then_with(||a.1.cmp(&b.1)));
    out
}
/// An import's reason, said plainly (official_mods.py writes them for its own log).
fn plain_reason(why:&str)->String{
    let w=why.trim().trim_end_matches('.');
    let lower=w.to_lowercase();
    if lower.contains("crc")||lower.contains("decode")||lower.contains("corrupt"){return "Its package file is damaged. Remove it and add it again.".into();}
    if lower.contains("newer")&&lower.contains("game"){return "It was made for a newer BTD6 than this install's data. Update BTD6, then run setup again.".into();}
    if lower.contains("towerfamily"){return "It adds or changes a whole new tower (a tower family), which RustTD6 can't import yet.".into();}
    if lower.contains("doesn't resolve")||lower.contains("no guid")||lower.contains("no such field")||lower.contains("isn't a shipped"){return format!("It changes something this BTD6 version's data doesn't have ({w}).");}
    if lower.contains("supported")||lower.contains("ported"){return format!("It uses a Mod Editor feature RustTD6 can't reproduce exactly yet ({w}).");}
    // "changes TowerModel.ignoreStun, FreezeModel.x, which RustTD6's game data doesn't read yet (...)": the settings by name.
    if let Some(list)=w.strip_prefix("changes ").and_then(|r|r.split_once(", which RustTD6")).map(|x|x.0){
        let names:Vec<String>=list.split(", ").map(|f|{
            let (of,what)=f.split_once('.').unwrap_or(("",f));
            let what=crate::spaced(what).to_lowercase();
            match crate::spaced(of.strip_suffix("Model").unwrap_or(of)).to_lowercase(){o if o.is_empty()=>format!("\u{201c}{what}\u{201d}"),o=>format!("\u{201c}{what}\u{201d} ({o})")}
        }).collect();
        return format!("It changes {}, which RustTD6 can't do yet.",names.join(", "));
    }
    let mut s=w.to_owned();if let Some(c)=s.get_mut(..1){c.make_ascii_uppercase();}s.push('.');s
}
/// How many reasons a greyed-out mod lists before "and N more".
const MAX_REASONS:usize=8;
/// The bullet list of an import's reasons: said plainly, each once (the importer words one reason
/// per operation, so a big mod repeats), the first few only.
fn plain_reasons(why:&[String])->String{
    let mut seen:Vec<String>=Vec::new();
    for w in why{let p=plain_reason(w);if !seen.contains(&p){seen.push(p);}}
    let more=seen.len().saturating_sub(MAX_REASONS);
    let mut lines:Vec<String>=seen.iter().take(MAX_REASONS).map(|p|format!("\u{2022} {p}")).collect();
    if more>0{lines.push(format!("\u{2022} ...and {more} more."));}
    lines.join("\n")
}
fn cards(root:&Path,catalog:&Catalog,downloads:&[crate::community_mods::Info],enabled:&HashSet<String>,overrides:&Overrides)->Vec<Card>{
    let mut found=HashSet::new();
    let studio=|code:&Option<String>|code.as_ref().and_then(|c|downloads.iter().find(|d|&d.code==c)).and_then(|d|d.icon.clone());
    let mut rows:Vec<_>=catalog.entries.iter().map(|e|{
        let source=mod_dir(root,&e.folder).and_then(|d|import_source(&d));
        let community=source.as_deref().and_then(community_code);
        match &e.manifest{
        Ok(m)=>{found.insert(m.id.clone());Card{key:m.id.clone(),id:Some(m.id.clone()),name:m.name.clone(),version:m.version.clone(),
            description:m.description.clone(),error:None,rules:m.resolved(overrides).unwrap_or_else(|_|m.on_new_sandbox.clone()),settings:m.settings.clone(),changes:m.content.len(),missing:false,icon:mod_icon(root,&e.folder,m.icon.as_deref()),
            author:m.author.clone(),accent:m.accent.clone(),gallery:mod_gallery(root,&e.folder,&m.gallery),
            created:source.clone().filter(|p|crate::mod_package::is_created_source(p)),btd6:source.is_some(),studio:studio(&community),community,pending:false,
            shaders:m.shaders.as_ref().map(|s|s.about.clone()),
            shader_problems:m.shaders.as_ref().and_then(|s|Some(crate::mod_shaders::static_problems(&mod_dir(root,&e.folder)?,s))).unwrap_or_default(),
            input:m.input.clone()}},
        Err(error)=>{
            // (An imported mod whose result doesn't load: the import's output, not the player's file.)
            let error=if source.is_some(){format!("RustTD6 imported this mod but can't load the result ({error}). Press Reload Mods to import it again.")}else{error.clone()};
            Card{error:Some(error),btd6:source.is_some(),studio:studio(&community),community,..Card::blank(format!("invalid:{}",e.folder),e.folder.clone())}
        }
    }}).collect();
    let mut missing:Vec<_>=enabled.difference(&found).cloned().collect();missing.sort();
    for id in missing{rows.push(Card{id:Some(id.clone()),missing:true,btd6:id.starts_with("btd6-"),
        error:Some("This mod is switched on but its files are missing or invalid. Restore them, or switch it off here.".into()),..Card::blank(format!("missing:{id}"),id)});}
    // BTD6 Mod Editor mods the import couldn't convert yet: listed greyed out with the reasons
    // (one made in RustTD6's own editor can be opened there again).
    for s in crate::official_mods::skipped(&modding::directory(root)){
        let created=Some(PathBuf::from(&s.source)).filter(|p|crate::mod_package::is_created_source(p)&&p.is_file());
        let community=community_code(Path::new(&s.source));
        let head=if created.is_some(){"RustTD6 can't apply this mod yet. Edit Mod to change or remove what it can't apply:"}
            else{"RustTD6 can't apply this mod yet; it stays here greyed out until it can:"};
        rows.push(Card{error:Some(format!("{head}\n{}",plain_reasons(&s.why))),author:"BTD6 Mod Editor".into(),created,btd6:true,studio:studio(&community),community,
            ..Card::blank(format!("btd6:{}",s.source),s.name)});
    }
    // Community downloads the import hasn't reached yet.
    for d in downloads{
        if rows.iter().any(|c|c.community.as_deref()==Some(d.code.as_str())){continue;}
        if !matches!(crate::community_mods::import_state(root,&d.code),crate::community_mods::Import::Pending){continue;}
        rows.push(Card{description:d.description.clone(),version:d.version.clone(),btd6:true,pending:true,community:Some(d.code.clone()),studio:d.icon.clone(),
            ..Card::blank(format!("pending:{}",d.code),d.name.clone())});
    }
    rows
}
/// Ranks rows by the saved order (unlisted ones after, as found).
fn apply_order(rows:&mut [Card],order:&[String]){
    let rank=|c:&Card|order.iter().position(|k|*k==c.key).unwrap_or(usize::MAX);
    rows.sort_by_key(|c|rank(c));
}
fn read_order(root:&Path)->Vec<String>{
    // (A damaged order file is kept aside as .mod_order.damaged.json; the list falls back to its default order.)
    crate::save_file::load_json(&modding::directory(root).join(ORDER_FILE)).unwrap_or_default()
}
/// The Mods page's sections (its list's tabs): 58.0's Mod Manager (BTD6-format mods), its Content
/// Browser's mods (the community list and add by code), and RustTD6's own mods (with the online
/// catalogue).
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
enum ModFilter{Manager,Browse,RustTD6}
/// BTD6's Enter Code icon (MainMenuUiAtlas), registered under this name by warm_icons.
const CODE_SPRITE:&str="mod-browser/EnterCodeIcon";
/// The online catalogue (mod_catalog.rs) and the gallery's place.
#[path = "browser_favourites.rs"]
mod favourites;

#[derive(Default)]
struct Extra{
    favourites: favourites::Favourites,
    /// A version being taken (mod_updates.rs): the download it replaces (TakeVersionAsync), the
    /// catalogue mod being updated from the Mod Manager, when "Successfully updated!" showed, and
    /// the update notes' generation last drawn.
    taking:Option<String>,updating:Option<String>,updated_at:Option<std::time::Instant>,updates_seen:u64,
    // Snapshot refreshed with the manager after installs, removals and imports.
    downloads: Vec<crate::community_mods::Info>,
    /// The gallery image shown (both tabs).
    gallery_at:usize,
    /// The catalogue: None until fetched (or while fetching), else its index or why not.
    index:Option<Result<crate::mod_catalog::Index,String>>,fetching:bool,
    worker:Option<crate::mod_catalog::Worker>,
    /// The listed mod shown, and whether the RustTD6 section shows it (else an installed mod).
    online_focus:usize,online_picked:bool,
    /// The saved list order (card keys, top first) and when the import status was last painted.
    order:Vec<String>,status_tick:Option<std::time::Instant>,
    /// 58.0's Mod Manager popup (ModManagerUI.prefab, grafted as `{BASE}/ModManager`): its row
    /// (SubscribedModItem), whether it is the view shown (else RustTD6's full Mods screen), the
    /// list parts' own layout in either view, and OK / the dimmed background was pressed.
    mm_row:Option<Node>,popup:bool,all_off:bool,all_off_req:Option<bool>,views:Vec<(String,[crate::uitree::Rt;2],[Option<crate::uitree::Layout>;2],[[i64;2];2])>,close:bool,
    /// 58.0's Content Browser (ContentBrowserUI, grafted as `{BASE}/ContentBrowser`) on its Mods
    /// tab: its mod card (ContentBrowserModPanel), whether it shows, its page, the Library tab
    /// (the mods added here) and its search field's text and focus.
    cb_card:Option<Node>,cb:bool,cb_page:usize,cb_library:bool,cb_query:String,cb_focus:bool,
    /// The listed mod whose page (ModPackageView, grafted as `{BASE}/ModPage`) shows over the
    /// Content Browser, and whether that page was grafted.
    cb_page_of:Option<String>,mod_page:bool,
    /// The RustTD6 Mods tab's mod open on the game's mod page (a catalogue id).
    cb_cat_of:Option<String>,
    /// A mod's details and settings (the gear on its Mod Manager row) shown over the Mod Manager.
    mm_details:bool,
    /// Catalogue images: asked for, and ready as sprites (and those to register).
    art_asked:HashSet<String>,art_ready:HashSet<String>,art_new:Vec<(String,PathBuf)>,
    /// The mod being installed.
    installing:Option<String>,
    /// The Community tab (community_mods.rs): the Add job, the code field, the listed download
    /// shown, and the import runs already reflected in the list.
    community:crate::community_mods::Worker,
    code:String,code_focus:bool,imports_seen:u64,
    /// The browsable list (community.json from the catalogue repo; community_mods.rs): None until
    /// fetched, its order, how many rows show, and the listed mod shown (by code) when one is picked.
    /// (`listing` is what the chunked mods index has loaded of the sort shown, community_index.rs;
    /// `listing_file`: an autotest's community.json instead.)
    listing:Option<Result<crate::community_mods::Listing,String>>,mods_index:crate::community_index::Loader,listing_file:bool,
    listing_sort:crate::community_mods::Sort,listing_limit:usize,listing_pick:Option<String>,
    /// Listed mods' packages (description, changes, icon), fetched as their rows come into view,
    /// and their Icon Studio icons composed from the player's own art (mod_icon.rs): the icon
    /// keys asked for, those registered as sprites, and those waiting to be.
    previews:crate::community_mods::Previews,painter:crate::mod_icon::Painter,
    icons_ready:HashSet<String>,icons_new:Vec<(String,PathBuf)>,icons_repaint:bool,preview_tick:Option<std::time::Instant>,
    /// Create Mod / Edit Mod asked for RustTD6's Mod Editor: a mod made there (Some(file)) or a new one (None).
    editor:Option<Option<PathBuf>>,
    /// 58.0's Creator Hub (CreatorHubUI, grafted as `{BASE}/CreatorHub`): its draft cell, whether
    /// it shows (and the page's parts it hid), the drafts shown (the latest first: the Continue
    /// card, then the cells from `hub_at`), and whether it opened the Mod Editor (closing that
    /// comes back to it).
    hub_cell:Option<Node>,hub:bool,hub_hid:Vec<String>,hub_drafts:Vec<(PathBuf,String,u32,usize,u64)>,hub_at:usize,hub_section:usize,hub_editing:bool,
    /// The hub's introduction to the Mod Editor (hub_info.rs).
    info:super::hub_info::HubInfo,
    /// The Content Browser's Challenges tab (community_index.rs): whether it is the tab shown, its
    /// card (ContentBrowserChallengePanel), the chunked index and its sort (community_index::SORTS),
    /// the challenges fetched by code from NK, the one whose rules show (ChallengeRulesScreen,
    /// grafted as `{BASE}/ContentBrowser/{CHAL_RULES}`) with its answer, Play waiting for that
    /// answer, Play's reason when it can't start, and the game Play asks for (frontend.rs).
    cb_ody:bool,cb_chal:bool,chal_card:Option<Node>,map_card:Option<Node>,chal_index:Option<crate::community_index::Loader>,chal_sort:usize,
    chal_fetch:crate::community_index::ChallengeFetch,chal_open:Option<String>,chal_body:Option<Result<serde_json::Value,String>>,
    chal_play:bool,chal_error:Option<String>,chal_rules:bool,rules_detail:Option<super::event_details::Detail>,
    play:Option<Option<(crate::community_index::Planned,String)>>,
    /// The cards' creator names, avatars, banners and win rates (card_info.rs), fetched for the cards shown.
    card_fetch:crate::card_info::Cards,
    /// The Maps tab (cb_chal is on with it: the cards and paging are the challenges'): its
    /// chunked index, the map being downloaded for Play (code and answer) and why one couldn't start.
    cb_maps:bool,nk_maps:crate::nk_maps::Lists,maps_index:Option<crate::community_index::Loader>,
    map_choice:Option<String>,map_job:Option<(String,std::sync::mpsc::Receiver<Result<serde_json::Value,String>>)>,
}
/// Listed mods shown at first, and added per Show More.
const LISTING_PAGE:usize=50;
struct NumberEdit {id:String,key:String,text:String,select_all:bool}
pub(super) struct Browser {
    root:PathBuf,catalog:Catalog,selected:HashSet<String>,overrides:Overrides,rows:Vec<Card>,focus:Option<usize>,
    query:String,search_focus:bool,filter:ModFilter,pub reset_list:bool,edit:Option<NumberEdit>,icons_dirty:bool,template:Node,button:Node,body:Node,title:Node,notice:Option<String>,pub reset_details:bool,pub pending:Option<Vec<String>>,pub pending_settings:Option<Overrides>,
    extra:Extra,
    /// How the page opens (set_entry).
    entry:u8,
    /// BTD6's carousel arrows and page pips (the gallery's), and each centred part of the
    /// screen's design position (`fit`).
    carousel:crate::welcome_popup::Carousel,design:Vec<(String,Vec2)>,
}
fn text_all(node:&mut Node,text:&str){if let Some(t)=&mut node.txt{t.text=text.into();}for child in &mut node.children{text_all(child,text);}}
fn place(node:&mut Node,anchor:Vec2,pivot:Vec2,pos:Vec2,size:Vec2){
    node.rt.amin=anchor;node.rt.amax=anchor;node.rt.pivot=pivot;node.rt.pos=pos;node.rt.size=size;node.rt.scale=Vec2::ONE;
}
fn replace_children(node:&mut Node,mut children:Vec<Node>){
    fn retain_rect(old:&Node,new:&mut Node){new.screen=old.screen;
        for child in &mut new.children{if let Some(previous)=old.children.iter().find(|n|n.name==child.name){retain_rect(previous,child);}}
    }
    for child in &mut children{if let Some(old)=node.children.iter().find(|n|n.name==child.name){retain_rect(old,child);}}
    node.children=children;
}
fn block()->Node{Node::from_json(&serde_json::json!({"name":"Block","active":true}))}
fn panel(name:&str,size:Vec2,color:Color)->Node{
    Node::from_json(&serde_json::json!({"name":name,"active":true,"rect":{"anchor_min":[0.5,0.5],"anchor_max":[0.5,0.5],"pivot":[0.5,0.5],"size":[size.x,size.y],"scale":[1,1]},
        "comps":[{"type":"Image","enabled":true,"sprite":"SmallSquareWhiteRound","m_Type":1,"color":[color.r,color.g,color.b,color.a]}]}))
}
/// Original Extras toggle geometry and ToggleOn/ToggleOff endpoint colors.
fn native_switch(on:bool)->Node{
    let mut toggle=block();toggle.name="Toggle".into();
    let mut track=panel("Bg",vec2(250.0,85.0),if on{Color::from_rgba(129,255,0,255)}else{Color::from_rgba(56,32,15,255)});
    if let Some(img)=&mut track.img{img.sprite=Some("SmallSquareWhite".into());}
    let mut knob=panel("BtnOn",vec2(150.0,150.0),WHITE);
    if let Some(img)=&mut knob.img{img.sprite=Some("BlueBtnCircleSmall".into());img.kind=0;img.preserve=true;}
    knob.rt.pos.x=if on{80.0}else{-80.0};toggle.children=vec![track,knob];toggle
}
fn native_button(node:&mut Node){
    if let Some(img)=&mut node.img{img.sprite=Some("BlueBtnLong".into());img.color=WHITE;img.kind=1;}
    if let Some(label)=node.find_mut("Text").and_then(|n|n.txt.as_mut()){label.color=WHITE;}
}
fn card_sprite(card:&Card)->String{if card.icon.is_some(){format!("mod-browser/{}/icon",card.key)}else{MODS_BUTTON_SPRITE.into()}}
/// The mod's folder, if it's inside the mods folder.
fn mod_dir(root:&Path,folder:&str)->Option<PathBuf>{
    let base=modding::directory(root).canonicalize().ok()?;
    let dir=base.join(folder).canonicalize().ok()?;dir.starts_with(&base).then_some(dir)
}
/// The manifest's icon (icon.png when not named): a PNG in the mod's folder, at most 512 x 512
/// and 1 MiB. Never read outside the mod folder.
fn mod_icon(root:&Path,folder:&str,icon:Option<&str>)->Option<PathBuf>{
    modding::mod_png(&mod_dir(root,folder)?,icon.unwrap_or("icon.png"),1024*1024,512)
}
/// The manifest's gallery images that pass (modding::mod_png with the gallery limits).
fn mod_gallery(root:&Path,folder:&str,paths:&[String])->Vec<PathBuf>{
    let Some(dir)=mod_dir(root,folder) else{return Vec::new()};
    paths.iter().take(modding::MAX_GALLERY).filter_map(|p|modding::mod_png(&dir,p,modding::GALLERY_BYTES,modding::GALLERY_SIDE)).collect()
}
/// A mod page's accent colour (modding::ACCENTS), or the screen's own.
fn accent(name:Option<&str>)->Color{
    name.and_then(|a|modding::ACCENTS.iter().find(|(n,_)|*n==a)).map_or(GOOD,|(_,c)|Color::from_rgba(c[0],c[1],c[2],255))
}
/// How far left of the panel's centre the header's icon and title sit (clear of Create Mod).
const TITLE_SHIFT:f32=-420.0;
fn native_theme(node:&mut Node){
    for path in ["Panel (1)","Panel (2)"]{node.set_active(&format!("{BASE}/{path}"),false);}
    for (path,sprite) in [("JukeboxBg","MainBGPanelBlue"),("TopInfo/Panel","MainBGPanelBlue"),
        ("AvailableTracks/InnerBg","BlueInsertPanelRound"),("Playlist/InnerBg","BlueInsertPanelRound"),("TrackPlayer","BlueInsertPanelRound")]{
        node.set_sprite(&format!("{BASE}/{path}"),Some(sprite));
        if let Some(img)=node.find_mut(&format!("{BASE}/{path}")).and_then(|n|n.img.as_mut()){img.color=WHITE;img.kind=1;}
    }
    node.set_active(&format!("{BASE}/TopInfo/Panel"),false);
    let centre=vec2(0.5,0.5);
    if let Some(bg)=node.find_mut(&format!("{BASE}/JukeboxBg")){place(bg,centre,centre,Vec2::ZERO,PANEL);}
    if let Some(header)=node.find_mut(&format!("{BASE}/TopInfo")){header.rt.pos=vec2(0.0,HEADER_Y);}
    // The title starts just right of the Mods icon, the two centred between Open Mods Folder and
    // Create Mod.
    if let Some(title)=node.find_mut(&format!("{BASE}/TopInfo/Title")){title.rt.pos.x=230.0+TITLE_SHIFT;title.rt.size.x=650.0;if let Some(t)=&mut title.txt{t.h=1;t.auto=true;t.min=48.0;t.max=t.size.max(48.0);t.wrap=false;}}
    let top=vec2(0.5,1.0);
    for (path,(x0,x1),list) in [("AvailableTracks",LIST_PANE,true),("Playlist",DETAILS_PANE,false)]{
        let w=x1-x0;
        if let Some(pane)=node.find_mut(&format!("{BASE}/{path}")){place(pane,centre,centre,vec2((x0+x1)*0.5,PANES_TOP-PANE_H*0.5),vec2(w,PANE_H));}
        if let Some(n)=node.find_mut(&format!("{BASE}/{path}/Title")){place(n,top,centre,vec2(0.0,-TITLE_H*0.5),vec2(w-80.0,110.0));}
        if let Some(n)=node.find_mut(&format!("{BASE}/{path}/InnerBg")){place(n,top,top,vec2(0.0,-TITLE_H),vec2(w,PANE_H-TITLE_H));}
        // The list's scroll view starts under its toolbar.
        let (from,to)=if list{(TITLE_H+20.0+TOOLBAR_H+20.0,25.0)}else{(TITLE_H+20.0,25.0)};
        if let Some(n)=node.find_mut(&format!("{BASE}/{path}/Scroll")){place(n,top,top,vec2(0.0,-from),vec2(w-2.0*SCROLL_INSET,PANE_H-from-to));}
        if let Some(n)=node.find_mut(&format!("{BASE}/{path}/Scroll/Container/Content")){n.rt.size.x=w-2.0*SCROLL_INSET;}
    }
    // Open Mods Folder and Reload Mods at either end of the header row.
    for (path,x) in [("AvailableTracks/AddAllBtn",LIST_PANE.0+50.0+330.0-(LIST_PANE.0+LIST_PANE.1)*0.5),("Playlist/RemoveAllBtn",DETAILS_PANE.1-50.0-330.0-(DETAILS_PANE.0+DETAILS_PANE.1)*0.5)]{
        let inner=path.rsplit('/').next().unwrap_or_default().to_owned();
        if let Some(n)=node.find_mut(&format!("{BASE}/{path}")){
            place(n,top,centre,vec2(x,HEADER_Y-PANES_TOP),vec2(660.0,150.0));
            if let Some(b)=n.find_mut(&inner){place(b,centre,centre,Vec2::ZERO,vec2(660.0,150.0));
                if let Some(t)=b.find_mut("Text"){t.rt.size=vec2(600.0,120.0);if let Some(t)=&mut t.txt{t.auto=true;t.min=36.0;t.max=56.0;}}}
        }
    }
    // Create Mod (RustTD6's Mod Editor) left of Reload Mods.
    if let Some(side)=node.find_mut(&format!("{BASE}/Playlist"))
        && let Some(mut b)=side.children.iter().find(|c|c.name=="RemoveAllBtn").cloned(){
            b.name="CreateModBtn".into();b.rt.pos.x-=700.0;
            if let Some(inner)=b.find_mut("RemoveAllBtn"){inner.name="CreateModBtn".into();}
            text_all(&mut b,"Create Mod");
            side.children.retain(|c|c.name!="CreateModBtn");side.children.push(b);
        }
    if let Some(footer)=node.find_mut(FOOTER){place(footer,centre,centre,vec2(0.0,FOOTER_Y),vec2(PANEL.x-100.0,120.0));}
    if let Some(base)=node.find_mut(BASE){
        base.children.retain(|c|c.name!="ModsIcon");
        let mut icon=panel("ModsIcon",vec2(220.0,220.0),WHITE);
        if let Some(img)=&mut icon.img{img.sprite=Some(MODS_BUTTON_SPRITE.into());img.preserve=true;}
        place(&mut icon,centre,centre,vec2(-185.0+TITLE_SHIFT,HEADER_Y+10.0),vec2(150.0,150.0));base.children.push(icon);
    }
    if let Some(title)=node.find_mut(&format!("{BASE}/TopInfo/Title")).and_then(|n|n.txt.as_mut()){title.color=GOOD;}
    for part in ["AvailableTracks/Title","Playlist/Title"]{
        if let Some(t)=node.find_mut(&format!("{BASE}/{part}")).and_then(|n|n.txt.as_mut()){t.color=GOOD;t.size=66.0;}
    }
}
/// The prototypes the Mod Manager's details are built from: its title and body text and its
/// button (the Jukebox page's). The Custom Rules editor builds its per-match settings page with
/// the same rows (`setting_rows`).
pub struct RowProtos<'a>{pub title:&'a Node,pub body:&'a Node,pub button:&'a Node}
/// The details' width.
pub const SETTINGS_W:f32=DW;
impl RowProtos<'_>{
    pub fn text(&self,name:&str,value:&str,height:f32,title:bool)->Node{
        let mut n=if title{self.title.clone()}else{self.body.clone()};n.name=name.into();n.active=true;
        place(&mut n,vec2(0.5,1.0),vec2(0.5,1.0),Vec2::ZERO,vec2(DW,height));
        n.le_pref=vec2(DW,height);n.le_min=vec2(-1.0,height);n.le_flex=vec2(-1.0,-1.0);
        if let Some(t)=&mut n.txt{t.text=value.into();t.h=1;t.v=512;t.wrap=true;t.auto=false;t.size=if title{66.0}else{55.0};t.color=if title{GOOD}else{MUTED};if !title{t.style=Default::default();}}
        n
    }
    pub fn para(&self,name:&str,value:&str,size:f32,width:f32)->Node{
        let width=if width>0.0{width}else{DW};
        let height=text_height(value,width,size);
        let mut n=self.text(name,value,height,false);
        n.rt.size.x=width;n.le_pref.x=width;
        if let Some(t)=&mut n.txt{t.size=size;t.max=size;t.min=(size*0.7).round();t.auto=true;t.v=256;}
        n
    }
    pub fn button(&self,name:&str,text:&str,size:Vec2)->Node {
        let mut button=self.button.clone();button.name=name.into();button.active=true;
        place(&mut button,vec2(0.5,1.0),vec2(0.5,1.0),Vec2::ZERO,size);
        text_all(&mut button,text);
        native_button(&mut button);
        if matches!(name,"Minus"|"Plus")&& let Some(img)=&mut button.img{img.sprite=Some("BlueBtnSquareSmall".into());}
        if let Some(label)=button.find_mut("Text") {
            label.rt.size=vec2(size.x-40.0,size.y-20.0);
            if let Some(t)=&mut label.txt{t.size=64.0;t.min=42.0;t.max=64.0;t.auto=true;}
        }
        button
    }
    /// A mod's settings as the Mod Manager shows them: the author's section headings, then per
    /// control a row `{key}` (its label, the number field, `{key}/Minus` and `{key}/Plus`) and the
    /// author's line under it. `value_of`: each control's current value (none: no row).
    pub fn setting_rows(&self,controls:&[(String,String,&modding::NumberSetting)],value_of:&dyn Fn(&str)->Option<f64>,accent:Color)->Vec<Node>{
        let mut children=Vec::new();
        let mut section:Option<&str>=None;
        for (key,label,control) in controls {
            let Some(value)=value_of(key) else{continue;};
            let (key,label)=(key.as_str(),label.as_str());
            // The author's section heading, label and line under it (manifest).
            if control.section.is_some()&&control.section.as_deref()!=section{
                section=control.section.as_deref();
                let mut head=self.text(&format!("Section_{key}"),section.unwrap_or_default(),100.0,true);
                if let Some(t)=&mut head.txt{t.color=accent;t.size=56.0;t.auto=true;t.min=40.0;t.max=56.0;}
                children.push(head);
            }
            // The label, the number field and - / + at the right end.
            let mut row=block();row.name=key.into();row.rt.size=vec2(DW,170.0);row.le_pref=row.rt.size;
            // (A switch: the label and the game's own toggle, itself the + of an off one and the - of an on one.)
            if control.switch {
                let mut name=self.text("Value",label,160.0,false);
                place(&mut name,vec2(0.0,0.5),vec2(0.0,0.5),Vec2::ZERO,vec2(DW-380.0,160.0));
                if let Some(t)=&mut name.txt{t.auto=true;t.min=38.0;t.max=55.0;}row.children.push(name);
                let on=value!=0.0;
                let mut toggle=native_switch(on);toggle.name=if on{"Minus"}else{"Plus"}.into();toggle.button=true;
                place(&mut toggle,vec2(0.0,0.5),vec2(0.5,0.5),vec2(DW-170.0,0.0),vec2(300.0,165.0));
                row.children.push(toggle);
                children.push(row);
                if let Some(about)=&control.description{
                    let mut line=self.para(&format!("About_{key}"),about,42.0,0.0);
                    if let Some(t)=&mut line.txt{t.color=Color::from_rgba(212,230,250,255);}
                    children.push(line);
                }
                continue;
            }
            let input_x=DW-710.0;
            let mut label=self.text("Value",label,160.0,false);
            place(&mut label,vec2(0.0,0.5),vec2(0.0,0.5),Vec2::ZERO,vec2(input_x-300.0-40.0,160.0));
            if let Some(t)=&mut label.txt{t.auto=true;t.min=38.0;t.max=55.0;}row.children.push(label);
            // (Named values can't be typed: - and + only.)
            let named=control.names.get(((value-control.min)/control.step) as usize);
            let mut input=panel(if named.is_some(){"Choice"}else{"Input"},vec2(600.0,140.0),Color::from_rgba(118,172,230,255));
            if let Some(img)=&mut input.img{img.ppum=3.0;}
            place(&mut input,vec2(0.0,0.5),vec2(0.5,0.5),vec2(input_x,0.0),vec2(600.0,140.0));
            let mut backing=panel("Backing",Vec2::ZERO,Color::from_rgba(42,76,120,255));
            backing.rt.amin=Vec2::ZERO;backing.rt.amax=Vec2::ONE;backing.rt.size=vec2(-10.0,-10.0);
            if let Some(img)=&mut backing.img{img.ppum=3.0;}input.children.push(backing);
            let mut number=self.text("Text",&named.cloned().unwrap_or_else(||super::account_preview::number(value)),120.0,false);
            place(&mut number,vec2(0.5,0.5),vec2(0.5,0.5),Vec2::ZERO,vec2(550.0,120.0));
            if let Some(t)=&mut number.txt{t.h=2;t.auto=true;t.min=36.0;t.max=60.0;}
            input.children.push(number);row.children.push(input);
            for (name,text,x,allowed) in [("Minus","-",DW-260.0,value>control.min),("Plus","+",DW-90.0,value<control.max)] {
                let mut button=self.button(name,text,vec2(140.0,140.0));
                place(&mut button,vec2(0.0,0.5),vec2(0.5,0.5),vec2(x,0.0),vec2(140.0,140.0));
                if !allowed{button.alpha=0.45;}row.children.push(button);
            }
            children.push(row);
            if let Some(about)=&control.description{
                let mut line=self.para(&format!("About_{key}"),about,42.0,0.0);
                if let Some(t)=&mut line.txt{t.color=Color::from_rgba(212,230,250,255);}
                children.push(line);
            }
        }
        children
    }
}
impl Browser {
    pub fn load(root:&Path,node:&mut Node)->Option<Self>{
        let template=Node::load(&root.join("ui/prefabs/JukeboxTrack.json"))?;
        let mut button=node.find(&format!("{BASE}/AvailableTracks/AddAllBtn/AddAllBtn"))?.clone();native_button(&mut button);
        let body=template.find("TrackName")?.clone();let title=node.find(&format!("{BASE}/AvailableTracks/Title"))?.clone();
        for path in ["BlockClicks","JewelBar","Playlist/EditTrack","AvailableTracks/FoundNothingTxt","Playlist/FoundNothingTxt"]{node.set_active(&format!("{BASE}/{path}"),false);}
        node.set_text(&format!("{BASE}/TopInfo/Title"),"RustTD6 Mods");
        node.set_text(&format!("{BASE}/AvailableTracks/Title"),"MODS");
        node.set_text(&format!("{BASE}/Playlist/Title"),"DETAILS");
        for (path,text) in [("AvailableTracks/AddAllBtn/AddAllBtn","Open Mods Folder"),("Playlist/RemoveAllBtn/RemoveAllBtn","Reload Mods")]{
            if let Some(b)=node.find_mut(&format!("{BASE}/{path}")){text_all(b,text);native_button(b);b.rt.size.x=600.0;
                if let Some(t)=b.find_mut("Text"){t.rt.size.x=550.0;}}
        }
        native_theme(node);
        let mut browser=Self{root:root.to_owned(),catalog:Catalog::scan(&modding::directory(root)),selected:modding::selected(root),overrides:modding::overrides(root),
            rows:Vec::new(),focus:None,query:String::new(),search_focus:false,filter:ModFilter::Manager,reset_list:false,edit:None,icons_dirty:true,template,button,body,title,notice:None,reset_details:false,pending:None,pending_settings:None,extra:Extra::default(),entry:0,
            carousel:crate::welcome_popup::Carousel::load(&root.join("ui/prefabs")),design:Vec::new()};
        browser.extra.favourites=favourites::Favourites::load(root);
        browser.extra.imports_seen=crate::official_mods::finished();
        browser.extra.order=read_order(root);
        // The Mods page opens on 58.0's Mod Manager popup (its prefab, when setup exported it).
        let popup=browser.graft_manager(node);
        browser.graft_browser(node);
        browser.graft_hub(node);
        browser.set_view(node,popup);
        // Autotest: RRBTD6_MODS_TAB=browse (or community) / rusttd6 / manager opens that section
        // of RustTD6's screen, RRBTD6_MODS_CODE=<text> types into the code field (no request is sent).
        if std::env::var_os("RRBTD6_AUTOTEST").is_some(){
            if std::env::var_os("RRBTD6_MODS_TAB").is_some(){browser.set_view(node,false);}
            match std::env::var("RRBTD6_MODS_TAB").unwrap_or_default().to_ascii_lowercase().as_str(){
                "community"|"browse"=>browser.filter=ModFilter::Browse,
                "rusttd6"|"online"=>{browser.filter=ModFilter::RustTD6;browser.fetch_index();}
                // (The game's Content Browser; RRBTD6_COMMUNITY_LISTING lists a file instead.)
                "content"=>{
                    if let Some(f)=std::env::var_os("RRBTD6_COMMUNITY_LISTING"){browser.extra.listing_file=true;browser.extra.listing=Some(std::fs::read(f).map_err(|e|e.to_string()).and_then(|b|crate::community_mods::parse_listing(&b)));}
                    // (RRBTD6_MODS_CHALLENGES: its Challenges tab; RRBTD6_CHALLENGE_PICK=<code>: that challenge's rules.)
                    if std::env::var_os("RRBTD6_MODS_CHALLENGES").is_some(){browser.extra.cb_chal=true;}
                    // (RRBTD6_MODS_MAPS: its Maps tab.)
                    if std::env::var_os("RRBTD6_MODS_MAPS").is_some(){browser.extra.cb_chal=true;browser.extra.cb_maps=true;}
                    // (RRBTD6_MODS_ODYSSEYS: its Odysseys tab; RRBTD6_MODS_LIBRARY: the Library tab.)
                    if std::env::var_os("RRBTD6_MODS_ODYSSEYS").is_some(){browser.extra.cb_ody=true;}
                    if std::env::var_os("RRBTD6_MODS_LIBRARY").is_some(){browser.extra.cb_library=true;}
                    if let Ok(code)=std::env::var("RRBTD6_CHALLENGE_PICK"){browser.extra.cb_chal=true;browser.open_challenge(&code,false);}
                    // (RRBTD6_MODS_QUERY=<text>: typed in the search; RRBTD6_MODS_SORT=<n>: that sort of the tab;
                    // RRBTD6_MODS_PAGE=<n>: that page, from 1.)
                    if let Ok(q)=std::env::var("RRBTD6_MODS_QUERY"){browser.extra.cb_query=q;}
                    if let Some(n)=std::env::var("RRBTD6_MODS_SORT").ok().and_then(|v|v.parse::<usize>().ok()){
                        browser.extra.chal_sort=n.min(crate::community_index::SORTS.len()-1);
                        if let Some(&(sort,_,_))=crate::community_mods::Sort::ALL.get(n){browser.extra.listing_sort=sort;}
                    }
                    if let Some(n)=std::env::var("RRBTD6_MODS_PAGE").ok().and_then(|v|v.parse::<usize>().ok()){browser.extra.cb_page=n.saturating_sub(1);}
                    // (RRBTD6_MODS_PICK=<code>: that card's mod page.)
                    if let Ok(code)=std::env::var("RRBTD6_MODS_PICK"){browser.extra.cb_page_of=Some(code);}
                    browser.show_browser(node);
                }
                _=>{}
            }
            if let Ok(code)=std::env::var("RRBTD6_MODS_CODE"){browser.extra.code=code;browser.extra.code_focus=true;}
            // RRBTD6_MODS_PICK=<code> shows that listed mod's page once the list arrives.
            if let Ok(code)=std::env::var("RRBTD6_MODS_PICK"){browser.extra.listing_pick=Some(code);}
            // RRBTD6_COMMUNITY_LISTING=<community.json> lists that file instead of downloading it.
            if browser.filter==ModFilter::Browse{
                match std::env::var_os("RRBTD6_COMMUNITY_LISTING"){
                    Some(f)=>{browser.extra.listing_file=true;browser.extra.listing=Some(std::fs::read(f).map_err(|e|e.to_string()).and_then(|b|crate::community_mods::parse_listing(&b)));}
                    // (The chunks come as the list asks for them: poll_community.)
                    None=>{}
                }
            }
            // RRBTD6_MOD_EDITOR=<screen> opens the Mod Editor on a new mod (mod_editor.rs).
            if std::env::var_os("RRBTD6_MOD_EDITOR").is_some(){browser.extra.editor=Some(None);}
        }
        // (A 16:9 window's canvas until the first frame says otherwise.)
        browser.fit(node,vec2(4622.0,2600.0));
        browser.rebuild(node);
        // Autotest: RRBTD6_MODS_BLOCKED shows the first greyed mod's blocked-reason popup.
        if std::env::var_os("RRBTD6_AUTOTEST").is_some()&&std::env::var_os("RRBTD6_MODS_BLOCKED").is_some()
            && let Some(card)=browser.rows.iter().find(|c|c.btd6&&c.blocked()&&!c.pending){show_blocked(node,card);}
        // Autotest: RRBTD6_MODS_HUB opens the Creator Hub.
        if std::env::var_os("RRBTD6_AUTOTEST").is_some()&&std::env::var_os("RRBTD6_MODS_HUB").is_some(){browser.show_hub(node);}
        Some(browser)
    }
    /// Scales the screen's design to the canvas (canvas units): each centred part of the screen
    /// by the same factor about the canvas centre, the panel's top kept under the back button.
    /// (JukeboxScreen's own scale is its open animation's.)
    pub fn fit(&mut self,node:&mut Node,canvas:Vec2){
        let k=fit_scale(canvas);let dy=-(TOP_RESERVE-EDGE)*0.5;
        let Some(base)=node.find_mut(BASE) else{return};
        for c in &mut base.children{
            if c.rt.amin!=Vec2::splat(0.5)||c.rt.amax!=Vec2::splat(0.5){continue;}
            let design=match self.design.iter().find(|(n,_)|*n==c.name){Some((_,p))=>*p,None=>{self.design.push((c.name.clone(),c.rt.pos));c.rt.pos}};
            c.rt.pos=design*k+vec2(0.0,dy);c.rt.scale=Vec2::splat(k);
        }
    }
    /// How the page opens next (frontend `mods_entry`): 0 the Mod Manager popup (the map select's
    /// Mod Manager button), 1 the Content Browser, 2 the Creator Hub (Social's Play / Create).
    /// `now`: a page just made, which shows it at once.
    pub fn set_entry(&mut self,node:&mut Node,entry:u8,now:bool){
        self.entry=entry;
        if now{self.apply_entry(node);}
    }
    fn apply_entry(&mut self,node:&mut Node){
        if self.entry==0{
            // Autotest: RRBTD6_MODS_DETAILS=<row> opens that Mod Manager row's details (its gear).
            if cfg!(not(test))&&std::env::var_os("RRBTD6_AUTOTEST").is_some()&& let Some(i)=std::env::var("RRBTD6_MODS_DETAILS").ok().and_then(|v|v.parse::<usize>().ok())
                && self.extra.popup&&i<self.rows.len(){eprintln!("autotest: mod details {i}");self.show_mm_details(node,Some(i));}
            return;
        }
        self.show_browser(node);
        if self.entry==2&&self.extra.cb{self.entry=1;self.show_hub(node);}
    }
    pub fn drop_deleted(&mut self, ids: &[String], node: &mut Node) {
        let before = self.selected.len();
        for id in ids {
            self.selected.remove(id);
        }
        if self.selected.len() != before {
            let mut v: Vec<_> = self.selected.iter().cloned().collect();
            v.sort();
            self.pending = Some(v);
        }
        self.reopen(node);
    }
    pub fn reopen(&mut self,node:&mut Node){
        // (Back from the Mod Editor the hub opened: the hub again.)
        let hub=std::mem::take(&mut self.extra.hub_editing)&&self.extra.hub;
        self.close_hub(node);
        self.reopen_page(node);
        if hub{self.show_hub(node);}
    }
    fn reopen_page(&mut self,node:&mut Node){
        node.set_text(&format!("{BASE}/TopInfo/Title"),"RustTD6 Mods");
        node.set_active(&format!("{BASE}/AvailableTracks/AddAllBtn"),true);node.set_active(&format!("{BASE}/Playlist/RemoveAllBtn"),true);
        node.set_active(&format!("{BASE}/Playlist/CreateModBtn"),true);
        self.catalog=Catalog::scan(&modding::directory(&self.root));self.selected=modding::selected(&self.root);self.overrides=modding::overrides(&self.root);
        self.extra.order=read_order(&self.root);
        self.set_view(node,true);
        self.edit=None;self.search_focus=false;self.reset_list=true;self.notice=None;self.icons_dirty=true;self.rebuild(node);
        self.apply_entry(node);
    }
    /// OK or the dimmed background of the Mod Manager popup was pressed: close the page as Back does.
    /// 58.0's all-mods switch (ModRegistry.AllModsOn, unticked = off) as the front end holds it.
    pub fn sync_all_off(&mut self,off:bool){self.extra.all_off=off;}
    /// The popup's AllModsToggle pressed: the new "all mods off" value, for the front end to save.
    pub fn take_all_mods(&mut self)->Option<bool>{self.extra.all_off_req.take()}
    pub fn take_close(&mut self)->bool{std::mem::take(&mut self.extra.close)}
    /// Grafts 58.0's Mod Manager popup (ModManagerUI.prefab) into the page as `{BASE}/ModManager`,
    /// its own list emptied (rows are SubscribedModItem clones in the page's scroll view, which
    /// takes the list's place while the popup shows). False when setup didn't export it.
    fn graft_manager(&mut self,node:&mut Node)->bool{
        let Some(mut mm)=Node::load(&self.root.join("ui/prefabs/ModManagerUI.json")) else{return false};
        let row=mm.find("Panel/List/Mask/Sorter/SubscribedModItem").cloned();
        let Some(row)=row else{return false};
        // (List/Mask/Sorter: its rect and layout are the scroll content's in the popup view.)
        let parts:Vec<(&str,&str)>=vec![("AvailableTracks","Panel"),("AvailableTracks/Scroll","Panel/List"),
            ("AvailableTracks/Scroll/Container","Panel/List/Mask"),("AvailableTracks/Scroll/Container/Content","Panel/List/Mask/Sorter")];
        let mut views=Vec::new();
        for (ours,theirs) in parts{
            let (Some(a),Some(b))=(node.find(&format!("{BASE}/{ours}")),mm.find(theirs)) else{return false};
            views.push((ours.to_owned(),[a.rt,b.rt],[a.layout.clone(),b.layout.clone()],[a.fit,b.fit]));
        }
        if let Some(s)=mm.find_mut("Panel/List/Mask/Sorter"){s.children.clear();}
        // Open Mods Folder and Reload Mods either side of OK (the game's Buttons row), blue.
        if let Some(buttons)=mm.find_mut("Panel/Buttons")
            && let Some(ok)=buttons.children.iter().find(|c|c.name=="OkButton").cloned(){
                let make=|name:&str,label:&str|{
                    let mut b=ok.clone();b.name=name.into();
                    if let Some(img)=&mut b.img{img.sprite=Some("BlueBtnLong".into());}
                    b.set_text("ConfirmText",&crate::lang::ours(label));
                    if let Some(t)=b.find_mut("ConfirmText").and_then(|n|n.txt.as_mut()){t.auto=true;t.min=36.0;t.max=t.size;t.wrap=false;}
                    b
                };
                let (open,reload)=(make("OpenFolderBtn","Open Mods Folder"),make("RefreshBtn","Reload Mods"));
                let at=buttons.children.iter().position(|c|c.name=="OkButton").unwrap_or(0);
                buttons.children.insert(at+1,reload);buttons.children.insert(at,open);
            }
        // A row's gear (as the Custom Rules editor's mod strip): its details and settings.
        let mut row=row;
        if let Some(actions)=row.find_mut("Button/ActionButtons"){
            let mut gear=Node::from_json(&serde_json::json!({"name":"Gear","active":true,
                "rect":{"anchor_min":[0.0,0.0],"anchor_max":[0.0,0.0],"pos":[0.0,0.0],"size":[150.0,150.0],"pivot":[0.5,0.5],"scale":[1.0,1.0]},
                "comps":[{"type":"Image","enabled":true,"sprite":GEAR_SPRITE,"m_PreserveAspect":1}]}));
            gear.active=true;
            let at=actions.children.iter().position(|c|c.name=="ModEnabledToggle").unwrap_or(actions.children.len());
            actions.children.insert(at,gear);
        }
        // ("All Mods" on one line, as the game shows it; this font's glyphs run a little wider.)
        if let Some(t)=mm.find_mut("Panel/AllModsToggle/Anim/TxtOn").and_then(|n|n.txt.as_mut()){t.wrap=false;t.min=22.0;}
        mm.name="ModManager".into();mm.active=false;
        let Some(base)=node.find_mut(BASE) else{return false};
        base.children.retain(|c|c.name!="ModManager");
        // (Under the scroll view, so the rows draw over the list's blue.)
        let at=base.children.iter().position(|c|c.name=="AvailableTracks").unwrap_or(base.children.len());
        base.children.insert(at,mm);
        self.extra.mm_row=Some(row);self.extra.views=views;
        // (The dim behind a mod's details over the Mod Manager.)
        if let Some(base)=node.find_mut(BASE){
            base.children.retain(|c|c.name!="DetailsDim");
            let mut dim=panel("DetailsDim",Vec2::ZERO,Color::new(0.0,0.0,0.0,0.6));
            dim.rt.amin=Vec2::ZERO;dim.rt.amax=Vec2::ONE;dim.active=false;
            if let Some(img)=&mut dim.img{img.sprite=Some("SmallSquareWhite".into());}
            let at=base.children.iter().position(|c|c.name=="Playlist").unwrap_or(base.children.len());
            base.children.insert(at,dim);
        }
        // The play-blocked notice pip's popup (ModItemView.ShowPlayBlockReason): the game's
        // CommonPopup with OK, over the Mod Manager.
        if let Some(mut p)=Node::load(&self.root.join("ui/prefabs/CommonPopup.json")){
            p.hide_named(&["Jewel","CashInfo","UserId","GameVersion","Cross","Tick","Spinner"]);
            p.set_active("AnimatedObject/Layout/Buttons/CancelButton",false);
            p.set_text("AnimatedObject/Layout/Buttons/ConfirmButton/ConfirmText","OK");
            if let Some(a)=p.find_mut("AnimatedObject"){a.rt.scale=Vec2::ONE;}
            let mut dim=panel("Dim",Vec2::ZERO,Color::new(0.0,0.0,0.0,0.45));
            dim.rt.amin=Vec2::ZERO;dim.rt.amax=Vec2::ONE;if let Some(img)=&mut dim.img{img.sprite=Some("SmallSquareWhite".into());}
            p.children.insert(0,dim);
            p.name="BlockedPopup".into();p.active=false;p.rt.amin=Vec2::ZERO;p.rt.amax=Vec2::ONE;p.rt.size=Vec2::ZERO;p.rt.pos=Vec2::ZERO;
            if let Some(base)=node.find_mut(BASE){base.children.retain(|c|c.name!="BlockedPopup");base.children.push(p);}
        }
        true
    }
    /// Shows the Mod Manager popup (`popup`) or RustTD6's full Mods screen.
    fn set_view(&mut self,node:&mut Node,popup:bool){
        let popup=popup&&self.extra.mm_row.is_some();
        if std::mem::take(&mut self.extra.mm_details){node.set_active(&format!("{BASE}/DetailsDim"),false);self.design.retain(|(n,_)|n!="Playlist");
            if let Some(pane)=node.find_mut(&format!("{BASE}/Playlist")){pane.rt.pos=vec2((DETAILS_PANE.0+DETAILS_PANE.1)*0.5,PANES_TOP-PANE_H*0.5);}}
        self.extra.popup=popup;
        if std::mem::take(&mut self.extra.cb){
            self.extra.cb_page_of=None;self.extra.chal_open=None;self.extra.chal_play=false;
            node.set_active(&format!("{BASE}/ContentBrowser"),false);node.set_active(&format!("{BASE}/AvailableTracks"),true);
            if self.extra.mm_row.is_none(){for part in ["JukeboxBg","TopInfo","Playlist","TrackPlayer","ModsIcon"]{node.set_active(&format!("{BASE}/{part}"),true);}}
        }
        if popup{self.filter=ModFilter::Manager;self.search_focus=false;self.extra.code_focus=false;
            // (ModManagerViewModel.SetService: CheckSubscriptionsAsync and MarkNewerVersionsSeen.)
            crate::mod_updates::manager_opened(&self.root);}
        if self.extra.mm_row.is_none(){return;}
        let k=usize::from(popup);
        for (path,rt,layout,fit) in &self.extra.views{
            if let Some(n)=node.find_mut(&format!("{BASE}/{path}")){n.rt=rt[k];n.layout=layout[k].clone();n.fit=fit[k];}
        }
        node.set_active(&format!("{BASE}/ModManager"),popup);
        for part in ["JukeboxBg","TopInfo","Playlist","TrackPlayer","ModsIcon"]{node.set_active(&format!("{BASE}/{part}"),!popup);}
        for part in ["Title","InnerBg","BrowserTools","AddAllBtn"]{node.set_active(&format!("{BASE}/AvailableTracks/{part}"),!popup);}
        if !popup{self.design.retain(|(n,_)|n!="AvailableTracks");}
        self.reset_list=true;
    }
    /// The Mod Manager's rows, indices into `rows`: BTD6-format mods first, then RustTD6's own
    /// (each in the list's order). One place to enable both kinds (DEVIATIONS.md "Mods").
    fn popup_ids(&self)->Vec<usize>{
        let mut ids:Vec<usize>=self.rows.iter().enumerate().filter(|(_,c)|c.btd6).map(|(i,_)|i).collect();
        ids.extend(self.rows.iter().enumerate().filter(|(_,c)|!c.btd6).map(|(i,_)|i));
        ids
    }
    /// The Mod Manager's rows (BTD6-format mods, in the list's order): SubscribedModItem clones.
    fn refresh_popup(&mut self,node:&mut Node){
        let Some(template)=self.extra.mm_row.clone() else{self.footer(node);return};
        let mut list=Vec::new();
        if let Some((text,bad,spin))=self.import_status(){
            let mut s=self.status_row(&text,bad,spin);
            let w=template.rt.size.x;s.rt.size.x=w;s.le_pref.x=w;
            if let Some(t)=s.find_mut("Text"){t.rt.size.x=w-200.0;}
            list.push(s);
        }
        let ids=self.popup_ids();
        for (k,&i) in ids.iter().enumerate(){
            // (Both kinds present: a plain line names each group.)
            if k==0||(self.rows[ids[k-1]].btd6&&!self.rows[i].btd6){
                let mut h=self.para("Group",if self.rows[i].btd6{"BTD6 mods"}else{"RustTD6 mods"},56.0,template.rt.size.x);
                if let Some(t)=&mut h.txt{t.color=WHITE;t.h=0;}
                list.push(h);
            }
            let card=&self.rows[i];
            let on=card.id.as_ref().is_some_and(|id|self.selected.contains(id));
            let mut row=template.clone();row.name=format!("Mod{i}");row.active=true;
            let b="Button";
            row.set_text(&format!("{b}/Content/ModNameTxt"),&card.name);
            let icon=if card.studio.is_some(){self.icon_sprite(card.studio.as_ref())}else{card_sprite(card)};
            // (The spinner while an Icon Studio icon is still being drawn, as the game's while it loads.)
            let loading=card.studio.is_some()&&icon==MODS_BUTTON_SPRITE;
            row.set_sprite(&format!("{b}/Content/ImageGroup/Mask/Img"),Some(if loading{"ModLoadingImage"}else{icon.as_str()}));
            if let Some(img)=row.find_mut(&format!("{b}/Content/ImageGroup/Mask/Img")).and_then(|n|n.img.as_mut()){img.preserve=true;}
            row.set_active(&format!("{b}/Content/ImageGroup/Mask/LoadingSpinner"),loading||card.pending);
            if let Some(n)=row.find_mut(&format!("{b}/Content/ImageGroup/Mask/LoadingSpinner")){n.spin_rate= -270.0;}
            // (No likes offline; the notice pip is the game's play-blocked button: why it can't apply.)
            row.set_active(&format!("{b}/Content/FavouriteIcon"),false);
            row.set_active(&format!("{b}/Content/NotificationPip"),card.blocked()&&!card.pending);
            row.set_active(&format!("{b}/EditMod"),card.created.is_some());
            row.set_active(&format!("{b}/ActionButtons/ExpandBtn"),false);
            // ModItemView's updateGroup: HasNewerVersion (ModItemViewModel.ShowNewerVersion).
            row.set_active(&format!("{b}/ActionButtons/UpdateMod"),self.newer_of(card).is_some());
            row.set_active(&format!("{b}/ActionButtons/CosmeticSlot"),false);
            row.set_active(&format!("{b}/ActionButtons/Gear"),true);
            row.set_active(&format!("{b}/SelectedBg"),false);
            row.set_active("AllAssets",false);
            let usable=card.id.is_some()&&(card.error.is_none()||on);
            row.set_active(&format!("{b}/ActionButtons/ModEnabledToggle/InsertImage/Tick"),on);
            row.set_text(&format!("{b}/ActionButtons/ModEnabledToggle/Text"),if on{"Enabled"}else{"Enable"});
            // (On one line, smaller where a language's word is long: at the game's least size it broke within the word.)
            if let Some(t)=row.find_mut(&format!("{b}/ActionButtons/ModEnabledToggle/Text")).and_then(|n|n.txt.as_mut()){t.wrap=false;t.min=26.0;}
            if let Some(t)=row.find_mut(&format!("{b}/ActionButtons/ModEnabledToggle"))&& !usable{t.alpha=0.45;if let Some(img)=&mut t.img{img.gray=true;}}
            for (name,allowed) in [("MoveUpButton",k>0&&self.rows[ids[k-1]].btd6==card.btd6),("MoveDownButton",k+1<ids.len()&&self.rows[ids[k+1]].btd6==card.btd6)]{
                if let Some(n)=row.find_mut(&format!("{b}/ListOrderButtons/{name}")){n.button=allowed;if !allowed{n.alpha=0.4;}}
            }
            list.push(row);
        }
        if ids.is_empty(){
            // (The older page's list is only as wide as a song's row.)
            let wide=node.find(&format!("{BASE}/ModManager")).is_some_and(|n|n.active);
            let mut p=self.para("Empty","No mods yet. Mods you add from Browse + Play on the Play Social screen, or made in BTD6 itself, show here.",56.0,if wide{template.rt.size.x}else{1440.0});
            if let Some(t)=&mut p.txt{t.color=WHITE;t.h=2;}
            list.push(p);
        }
        if let Some(content)=node.find_mut(LIST){replace_children(content,list);}
        // AllModsToggle shows ModRegistry.AllModsOn (SetService binds AllEnabled to it): the same
        // flag as the Mods tick in the extra settings; each mod's own switch is kept.
        let on=!self.extra.all_off;
        let toggle=format!("{BASE}/ModManager/Panel/AllModsToggle/Anim");
        if let Some(n)=node.find_mut(&format!("{toggle}/BtnOn")){n.rt.pos.x=if on{90.0}else{-90.0};}
        node.set_img_color(&format!("{toggle}/Bg"),if on{Color::from_rgba(129,255,0,255)}else{Color::new(0.2196,0.1255,0.0588,1.0)});
        self.footer(node);
    }
    /// The popup's clicks: OK / the background, All Mods, a row's Enable / order / Edit / notice
    /// pip / the row itself (its page, in RustTD6's screen), RustTD6 Mods.
    fn click_popup(&mut self,node:&mut Node,pointer:Vec2)->bool{
        let hit=|n:&Node,path:&str|n.rect(path).is_some_and(|r|r.contains(pointer));
        let p=format!("{BASE}/ModManager");
        // (The blocked-reason popup takes every click until OK.)
        if node.find(&format!("{BASE}/BlockedPopup")).is_some_and(|n|n.active){
            if hit(node,&format!("{BASE}/BlockedPopup/AnimatedObject/Layout/Buttons/ConfirmButton")){node.set_active(&format!("{BASE}/BlockedPopup"),false);}
            return true;
        }
        if hit(node,&format!("{p}/Panel/Buttons/OkButton")){self.extra.close=true;return true;}
        if hit(node,&format!("{p}/Panel/Buttons/OpenFolderBtn")){
            self.notice=open_folder(&modding::directory(&self.root)).err();self.refresh_popup(node);return true;
        }
        if hit(node,&format!("{p}/Panel/Buttons/RefreshBtn")){self.reload_mods(node);return true;}
        if hit(node,&format!("{p}/Panel/AllModsToggle")){
            self.extra.all_off=!self.extra.all_off;self.extra.all_off_req=Some(self.extra.all_off);
            self.notice=None;self.rebuild(node);return true;
        }
        let in_list=node.in_view(&format!("{p}/Panel/List/Mask"),pointer);
        let ids=self.popup_ids();
        for (k,&i) in ids.iter().enumerate(){
            if !in_list{break;}
            let row=format!("{LIST}/Mod{i}/Button");
            if hit(node,&format!("{row}/ActionButtons/ModEnabledToggle")){self.toggle(node,i);return true;}
            for (name,up) in [("MoveUpButton",true),("MoveDownButton",false)]{
                if hit(node,&format!("{row}/ListOrderButtons/{name}")){
                    let j=if up{k.checked_sub(1)}else{Some(k+1).filter(|j|*j<ids.len())};
                    if let Some(j)=j.filter(|j|self.rows[ids[*j]].btd6==self.rows[i].btd6){self.swap_rows(ids[k],ids[j]);self.refresh_popup(node);}
                    return true;
                }
            }
            if hit(node,&format!("{row}/Content/NotificationPip"))&&node.find(&format!("{BASE}/BlockedPopup")).is_some(){
                show_blocked(node,&self.rows[i]);
                return true;
            }
            if hit(node,&format!("{row}/ActionButtons/UpdateMod/UpdateButton")){
                self.update_row(node,i);
                return true;
            }
            if hit(node,&format!("{row}/ActionButtons/Gear")){self.show_mm_details(node,Some(i));return true;}
            if hit(node,&format!("{row}/EditMod/EditButton")){
                if let Some(path)=self.rows[i].created.clone(){self.extra.editor=Some(Some(path));}
                return true;
            }
            if hit(node,&row){
                // (The game's own screen has no page behind a row either: RustTD6's full mods screen is gone, DEVIATIONS.md "Mods".)
                return true;
            }
        }
        // (Outside the panel: the dimmed background closes the popup.)
        if hit(node,&format!("{p}/Close"))&&!hit(node,&format!("{p}/Panel/BG")){self.extra.close=true;return true;}
        false
    }
    /// Reload Mods: the Mods folder scanned again, BTD6 Mod Editor mods re-imported (they list on
    /// the next reload), the enabled mods reloaded.
    fn reload_mods(&mut self,node:&mut Node){
        crate::official_mods::refresh_in_background(&self.root);
        if self.filter==ModFilter::RustTD6&&!self.extra.fetching&&!matches!(self.extra.index,Some(Ok(_))){self.fetch_index();}
        self.catalog=Catalog::scan(&modding::directory(&self.root));self.notice=None;self.reset_details=true;self.reset_list=true;self.icons_dirty=true;
        let mut ids:Vec<_>=self.selected.iter().cloned().collect();ids.sort();self.pending=Some(ids);
        self.rebuild(node);
    }
    /// A mod's details over the Mod Manager (its row's gear), or none: the details pane, centred,
    /// over a dim; its settings apply to every match (a Custom match's rules can set their own).
    fn show_mm_details(&mut self,node:&mut Node,row:Option<usize>){
        if row.is_none()&&self.edit.is_some(){self.commit_edit(node);self.edit=None;}
        self.extra.mm_details=row.is_some();
        if let Some(i)=row{self.focus=Some(i);self.extra.online_picked=false;self.extra.gallery_at=0;self.reset_details=true;}
        let on=self.extra.mm_details;
        // (Over the Mod Manager: the dim, then the pane, drawn last.)
        if on&& let Some(base)=node.find_mut(BASE){
            for name in ["DetailsDim","Playlist"]{
                if let Some(i)=base.children.iter().position(|c|c.name==name){let c=base.children.remove(i);base.children.push(c);}
            }
        }
        node.set_active(&format!("{BASE}/DetailsDim"),on);
        node.set_active(&format!("{BASE}/Playlist"),on);
        for b in ["RemoveAllBtn","CreateModBtn"]{node.set_active(&format!("{BASE}/Playlist/{b}"),!on);}
        node.set_text(&format!("{BASE}/Playlist/Title"),&if on{crate::lang::ours("MOD SETTINGS")}else{"DETAILS".to_owned()});
        // (Its design place: the middle, or its own beside the list; `fit` scales it from there.)
        self.design.retain(|(n,_)|n!="Playlist");
        if let Some(pane)=node.find_mut(&format!("{BASE}/Playlist")){pane.rt.pos=vec2(if on{0.0}else{(DETAILS_PANE.0+DETAILS_PANE.1)*0.5},PANES_TOP-PANE_H*0.5);}
        if on{self.details(node);}
    }
    /// Clicks while a mod's details show over the Mod Manager: outside the pane closes them.
    fn click_mm_details(&mut self,node:&mut Node,pointer:Vec2)->bool{
        if node.rect(&format!("{BASE}/Playlist")).is_some_and(|r|!r.contains(pointer)){self.show_mm_details(node,None);self.refresh_popup(node);return true;}
        self.click_details(node,pointer);
        if self.extra.mm_details{self.details(node);}
        true
    }
    /// The details pane's clicks: a number field, the gallery, Edit Mod, Remove (an NK download, or
    /// a mod installed from RustTD6's catalogue), the shader switch, Reset to Defaults, - and +.
    fn click_details(&mut self,node:&mut Node,pointer:Vec2)->bool{
        if node.rect(&format!("{DETAILS}/Header/ResetSettings")).is_some_and(|r|r.contains(pointer)){self.edit=None;}
        let keys:Vec<String>=self.focus.and_then(|i|self.rows.get(i)).map(|c|c.settings.controls().into_iter().map(|(k,_,_)|k).collect()).unwrap_or_default();
        let input=keys.into_iter().find(|key|node.rect(&format!("{DETAILS}/{key}/Input")).is_some_and(|r|r.contains(pointer)));
        if let Some(edit)=&self.edit{
            if input.as_deref()==Some(edit.key.as_str()){return true;}
            if !self.commit_edit(node){return true;}
        }
        if let Some(key)=input{self.begin_edit(node,&key);return true;}
        if let Some(n)=self.focus.and_then(|i|self.rows.get(i)).map(|c|c.gallery.len()).filter(|&n|n>1)
            && self.gallery_click(node,pointer,n){return true;}
        let hit=|path:&str|node.rect(path).is_some_and(|r|r.contains(pointer));
        if hit(&format!("{DETAILS}/Header/EditMod")){
            if let Some(path)=self.focus.and_then(|i|self.rows.get(i)).and_then(|c|c.created.clone()){self.extra.editor=Some(Some(path));}
            return true;
        }
        if hit(&format!("{DETAILS}/Header/RemoveCommunity")){
            if let Some(card)=self.focus.and_then(|i|self.rows.get(i)).cloned()
                && let Some(code)=&card.community{self.remove_download(code,&card.name);}
            self.show_mm_details(node,None);self.reset_details=true;self.rebuild(node);return true;
        }
        if hit(&format!("{DETAILS}/RemoveButton")){
            if let Some(card)=self.focus.and_then(|i|self.rows.get(i)).cloned()
                && let Some(id)=&card.id{
                    match crate::mod_catalog::uninstall(&modding::directory(&self.root),id){
                        Ok(())=>{
                            if self.selected.remove(id){let mut v:Vec<_>=self.selected.iter().cloned().collect();v.sort();self.pending=Some(v);}
                            self.catalog=Catalog::scan(&modding::directory(&self.root));self.icons_dirty=true;
                            self.notice=Some(format!("Removed {}.",card.name));
                        }
                        Err(e)=>self.notice=Some(e),
                    }
                }
            self.show_mm_details(node,None);self.reset_details=true;self.rebuild(node);return true;
        }
        if let Some(card)=self.focus.and_then(|i|self.rows.get(i)).cloned().filter(|c|c.error.is_none()) {
            if let (Some(_),Some(id))=(&card.shaders,&card.id)
                && hit(&format!("{DETAILS}/sw_shader_use/Toggle")){
                    let on=crate::shader_guard::mod_on(&crate::read_settings(&self.root),id);
                    crate::shader_guard::set_mod_on(&self.root,id,!on);
                    self.rebuild(node);return true;
                }
            if hit(&format!("{DETAILS}/Header/ResetSettings")) {
                if let Some(id)=&card.id{self.overrides.remove(id);}
                self.pending_settings=Some(self.overrides.clone());self.notice=None;self.rebuild(node);return true;
            }
            for (key,_,control) in card.settings.controls() {
                let Some(value)=card.rules.get(&key) else{continue;};
                for (action,direction) in [("Minus",-1.0),("Plus",1.0)] {
                    if hit(&format!("{DETAILS}/{key}/{action}")) {
                        let next=control.adjust(value,direction);
                        if next!=value {
                            let id=card.id.as_ref().unwrap();
                            let mut rules=card.rules.clone();rules.set(&key,next);
                            self.overrides.insert(id.clone(),rules.saved(&card.settings));
                            self.pending_settings=Some(self.overrides.clone());self.notice=None;self.rebuild(node);
                        }
                        return true;
                    }
                }
            }
        }
        false
    }
    /// Swaps two rows' places in the list order and saves it (`.mod_order.json`).
    fn swap_rows(&mut self,a:usize,b:usize){
        let focus=self.focus.map(|f|if f==a{b}else if f==b{a}else{f});
        self.rows.swap(a,b);self.focus=focus;
        self.extra.order=self.rows.iter().map(|c|c.key.clone()).collect();
        let dir=modding::directory(&self.root);
        let _=crate::save_file::write_json(&dir.join(ORDER_FILE),&self.extra.order);
        crate::mod_merge::prepare(&self.root);
    }
    /// Grafts 58.0's Content Browser (ContentBrowserUI's ContentBrowser, its mod card from
    /// ContentBrowserModPanel) as `{BASE}/ContentBrowser`, on its Mods tab: the other content
    /// types, advanced search, accolades and the Nexus / curation buttons are left out (no NK
    /// account). False when setup didn't export it.
    fn graft_browser(&mut self,node:&mut Node)->bool{
        let Some(scene)=Node::load(&self.root.join("ui/prefabs/ContentBrowserUI.json")) else{return false};
        let Some(card)=Node::load(&self.root.join("ui/prefabs/ContentBrowserModPanel.json")) else{return false};
        let Some(mut cb)=scene.find("Canvas/ContentBrowser").cloned() else{return false};
        cb.common=None;cb.active=false;
        unsafe_area(&mut cb);
        // (Its Open clip, not in the prefab, leaves the panel 20 units above the prefab's place: the real screen.)
        if let Some(n)=cb.find_mut("Container"){n.rt.pos.y=0.0;}
        cb.children.retain(|c|c.name!="AccoladeNotificationsPanel");
        let c="Container";let vl=format!("{c}/CenterGroup/VerticalLayout");
        for part in ["JewelBar","AccoladeNexusBtnGroup","CenterGroup/AdvancedSearchPanel","ButtonsGroup/ContinueBtn","ButtonsGroup/CurationBtn","FlavorDropdown/FeaturedImage"]{cb.set_active(&format!("{c}/{part}"),false);}
        // (Advanced search filters aren't built, NOT_BUILT.md: their gear is hidden.)
        for part in ["SearchBar/AdvancedSearchBtn","SearchBar/ModType","ScrollArea/RequiresInternetTxt"]{cb.set_active(&format!("{vl}/{part}"),false);}
        // The filter tabs: FiltersLayout's children expand (childForceExpandWidth), so it is
        // flexible in FiltersBar and fills the bar, a quarter for each tab. Mods and Challenges
        // (when setup exported its card) are the ones this browser has: the others show dimmed
        // and don't switch.
        if let Some(f)=cb.find_mut(&format!("{vl}/FiltersBar/FiltersLayout")){f.le_flex.x=1.0;}
        // (ContentBrowser.chalPanelTemplate.)
        self.extra.chal_card=Node::load(&self.root.join("ui/prefabs/ContentBrowserChallengePanel.json"));
        self.extra.map_card=Node::load(&self.root.join("ui/prefabs/ContentBrowserMapPanel.json"));
        // (The Odysseys tab is RustTD6's own mods, last: Challenges, Maps, Mods, RustTD6 Mods.)
        if let Some(l)=cb.find_mut(&format!("{vl}/FiltersBar/FiltersLayout"))
            && let Some(i)=l.children.iter().position(|c|c.name=="OdysseysTog"){let t=l.children.remove(i);l.children.push(t);}
        for tab in ["ChallengesTog","OdysseysTog","MapsTog"]{
            if (tab!="OdysseysTog"&&self.extra.chal_card.is_some())||tab=="OdysseysTog"{continue;}
            if let Some(t)=cb.find_mut(&format!("{vl}/FiltersBar/FiltersLayout/{tab}")){t.alpha=0.5;}
        }
        // Create's icon for the Mods tab (ContentBrowser.ShowCreateIcon: createBtnIconSprites,
        // one per tab; Mods is the fourth).
        if let Some(icon)=script_field(&self.root.join("ui/prefabs/ContentBrowserUI.json"),"ContentBrowser","createBtnIconSprites").and_then(|v|v.get(3).and_then(|s|s.as_str()).map(str::to_owned)){
            cb.set_sprite(&format!("{c}/ButtonsGroup/CreateBtn"),Some(&icon));
        }
        if let Some(g)=cb.find_mut(&format!("{vl}/ScrollArea/Viewport/GridLayoutGroup")){
            g.children.clear();
            // (ContentBrowser sets the cell to its panel template's size.)
            if let Some(crate::uitree::Layout::Grid{cell,spacing,..})=&mut g.layout{*cell=card.rt.size;if spacing.x<20.0{*spacing=vec2(40.0,40.0);}}
        }
        // A card's page over the browser (ModPanel.OnOpenClicked -> ShowPublishedModAsync).
        if let Some(page)=mod_page(&self.root){cb.children.push(page);self.extra.mod_page=true;}
        // A challenge's rules over the browser (ChallengeRulesScreen), with the card's Play.
        if let Some(rules)=self.extra.chal_card.as_ref().and_then(|card|rules_page(&self.root,card)){cb.children.push(rules);self.extra.chal_rules=true;}
        let Some(base)=node.find_mut(BASE) else{return false};
        base.children.retain(|c|c.name!="ContentBrowser");cb.name="ContentBrowser".into();base.children.push(cb);
        self.extra.cb_card=Some(card);
        true
    }
    /// Grafts 58.0's Creator Hub (CreatorHubUI's CreatorHub, which the Content Browser's Create
    /// opens on the Mods tab) as `{BASE}/CreatorHub`: the rail of creation kinds, the Continue
    /// card and the draft grid. Accolades, Nexus, Play, sharing and deleting
    /// (NK account, the game's editor session) are left out.
    fn graft_hub(&mut self,node:&mut Node){
        let Some(scene)=Node::load(&self.root.join("ui/prefabs/CreatorHubUI.json")) else{return};
        let Some(mut hub)=scene.find("Canvas/CreatorHub").cloned() else{return};
        hub.common=None;hub.active=false;hub.name=HUB.into();unsafe_area(&mut hub);
        hub.children.retain(|c|c.name!="AccoladeNotificationsPanel");
        hub.set_active("Content/AccoladeNexusBtnGroup",false);
        self.extra.info=super::hub_info::HubInfo::new(&self.root,&mut hub);
        let root="Content/Panel/HubRoot";
        // (The Odyssey row goes: RustTD6 has no Odysseys, and the row only said so.)
        if let Some(rail)=hub.find_mut(&format!("{root}/Rail")){for (c,name) in rail.children.iter_mut().zip(HUB_ROWS){c.name=name.into();}rail.children.retain(|c|c.name!="Odyssey");}
        let card=format!("{root}/Detail/Content/ContinueCard");
        for p in ["Thumb/Fit/SharedGroup","Thumb/Fit/DeleteButton","Thumb/AccoladeDisplay","Buttons/PlayButton"]{hub.set_active(&format!("{card}/{p}"),false);}
        let Some(grid)=hub.find_mut(&format!("{root}/Detail/Content/DraftGrid")) else{return};
        let Some(mut cell)=grid.children.iter().find(|c|c.name=="CreatorHubDraftCell").cloned() else{return};
        grid.children.retain(|c|c.name!="CreatorHubDraftCell");
        for p in ["Thumb/AccoladeDisplay","Thumb/DeleteButton","Thumb/Fit/SharedGroup"]{cell.set_active(p,false);}
        let Some(base)=node.find_mut(BASE) else{return};
        base.children.retain(|c|c.name!=HUB);base.children.push(hub);
        self.extra.hub_cell=Some(cell);
    }
    /// Opens the Creator Hub over the page (RustTD6's Mod Editor when setup didn't export it).
    fn show_hub(&mut self,node:&mut Node){
        if self.extra.hub_cell.is_none(){self.extra.editor=Some(None);return;}
        if !self.extra.hub{
            let Some(base)=node.find_mut(BASE) else{return};
            self.extra.hub_hid=base.children.iter().filter(|c|c.active&&c.name!=HUB).map(|c|c.name.clone()).collect();
            for c in &mut base.children{c.active=c.name==HUB;}
            self.extra.hub=true;self.extra.hub_at=0;self.extra.hub_section=0;
        }
        // (Autotest: RRBTD6_HUB_SECTION=1 (Challenges) or 3 (Maps).)
        if cfg!(not(test))&&std::env::var_os("RRBTD6_AUTOTEST").is_some()&& let Some(n)=std::env::var("RRBTD6_HUB_SECTION").ok().and_then(|v|v.parse::<usize>().ok()){self.extra.hub_section=if n==2{0}else{n.min(3)};}
        self.refresh_hub(node);
    }
    fn close_hub(&mut self,node:&mut Node){
        if !std::mem::take(&mut self.extra.hub){return;}
        if let Some(hub)=node.find_mut(&format!("{BASE}/{HUB}")){self.extra.info.put_away(hub);hub.active=false;}
        for n in std::mem::take(&mut self.extra.hub_hid){node.set_active(&format!("{BASE}/{n}"),true);}
    }
    /// The hub's Mods row (selected: its drafts and when the last was saved; the other kinds
    /// dimmed), the Continue card (the last saved, Edit Mod) and the draft grid (New, the drafts,
    /// More when they don't fit: it pages on).
    fn refresh_hub(&mut self,node:&mut Node){
        let Some(template)=self.extra.hub_cell.clone() else{return};
        self.extra.hub_drafts=hub_drafts(&self.root);
        let drafts=&self.extra.hub_drafts;
        let h=format!("{BASE}/{HUB}/Content/Panel/HubRoot");
        for (i,row) in HUB_ROWS.iter().enumerate(){
            let r=format!("{h}/Rail/{row}");
            node.set_active(&format!("{r}/BgSelected"),i==self.extra.hub_section);
            let (count,last)=if i==0{(drafts.len(),drafts.first().map(|d|hub_ago(d.4,1)).unwrap_or_default())}else{(0,String::new())};
            node.set_text(&format!("{r}/Content/TextCol/Row/CountPill/Text"),&hub_drafts_text(count));
            node.set_text(&format!("{r}/Content/TextCol/LastEdited"),&last);
            if i>0&&i!=self.extra.hub_section{if let Some(n)=node.find_mut(&r){n.alpha=0.5;}}else if let Some(n)=node.find_mut(&r){n.alpha=1.0;}
        }
        let section=self.extra.hub_section;
        let msg=match section{1=>"RustTD6 does not save challenges yet. A co-op lobby's Custom match rules are edited there.",3=>"RustTD6 does not support the Map Maker yet.",_=>""};
        let mut note=self.para("SectionMsg",msg,48.0,1200.0);
        note.rt.amin=Vec2::new(0.5,0.5);note.rt.amax=Vec2::new(0.5,0.5);note.rt.pos=Vec2::ZERO;note.layout=None;
        if let Some(t)=&mut note.txt{t.color=WHITE;}
        if let Some(d)=node.find_mut(&format!("{h}/Detail")){
            d.children.retain(|c|c.name!="SectionMsg");
            if section>0{d.children.push(note);}
        }
        node.set_active(&format!("{h}/Detail/Content"),section==0);
        let c=format!("{h}/Detail/Content/ContinueCard");
        node.set_active(&c,!drafts.is_empty());
        if let Some(d)=drafts.first(){
            node.set_text(&format!("{c}/TextCol/Header"),&hub_ago(d.4,2));
            node.set_text(&format!("{c}/TextCol/Name"),&d.1);
            node.set_text(&format!("{c}/TextCol/MetaRow/Meta"),&hub_assets_text(d.3));
        }
        // (A 4 x 2 grid: New, then up to 7 drafts, or 6 and More.)
        let at=self.extra.hub_at.min(drafts.len());
        let rest=&drafts[at..];
        let show_more=drafts.len()>7;
        let has_more=show_more&&rest.len()>6;
        let cells:Vec<Node>=rest.iter().take(if show_more{6}else{7}).enumerate().map(|(k,d)|{
            let mut cell=template.clone();cell.name=format!("Draft{k}");cell.active=true;
            cell.set_text("Row/Name",&d.1);cell.set_text("Row/When",&hub_ago(d.4,0));
            cell
        }).collect();
        let more_count=rest.len().saturating_sub(6);
        if let Some(g)=node.find_mut(&format!("{h}/Detail/Content/DraftGrid")){
            let new=g.children.iter().find(|c|c.name=="NewCellBtn").cloned();
            let mut more_cell=g.children.iter().find(|c|c.name=="MoreCell").cloned();
            if let Some(m)=&mut more_cell{
                m.active=show_more;
                m.set_text("Count",&if has_more{format!("+{more_count} more")}else{"First page".into()});
            }
            g.children=new.into_iter().chain(cells).chain(more_cell).collect();
        }
    }
    /// Clicks on the Creator Hub (it covers the page): Continue / Edit Mod and a draft open it in
    /// the Mod Editor, New a new mod, More the next drafts.
    fn click_hub(&mut self,node:&mut Node,pointer:Vec2)->bool{
        let hit=|n:&Node,path:&str|n.rect(path).is_some_and(|r|r.contains(pointer));
        if let Some(hub)=node.find_mut(&format!("{BASE}/{HUB}")){
            if self.extra.info.click(hub,pointer){return true;}
            if hit(hub,super::hub_info::BUTTON){self.extra.info.open(hub,false);return true;}
        }
        let rail=format!("{BASE}/{HUB}/Content/Panel/HubRoot/Rail");
        for (i,row) in HUB_ROWS.iter().enumerate(){
            if hit(node,&format!("{rail}/{row}")){self.extra.hub_section=i;self.refresh_hub(node);return true;}
        }
        if self.extra.hub_section>0{return true;}
        let h=format!("{BASE}/{HUB}/Content/Panel/HubRoot/Detail/Content");
        let at=self.extra.hub_at.min(self.extra.hub_drafts.len());
        let mut open=None;
        if hit(node,&format!("{h}/ContinueCard")){open=self.extra.hub_drafts.first().map(|d|Some(d.0.clone()));}
        else if hit(node,&format!("{h}/DraftGrid/NewCellBtn")){
            // (The first new mod: the introduction, then the editor as it closes. ModCreationSource.CreateNewAsync 58.2 @0x180652d60.)
            if let Some(hub)=node.find_mut(&format!("{BASE}/{HUB}"))&&self.extra.info.first_time(&self.root){self.extra.info.open(hub,true);return true;}
            open=Some(None);
        }
        else if hit(node,&format!("{h}/DraftGrid/MoreCell")){
            self.extra.hub_at=if self.extra.hub_at+6>=self.extra.hub_drafts.len(){0}else{self.extra.hub_at+6};
            self.refresh_hub(node);
            return true;
        }
        else if let Some(d)=self.extra.hub_drafts[at..].iter().take(if self.extra.hub_drafts.len()>7{6}else{7}).enumerate().find(|(k,_)|hit(node,&format!("{h}/DraftGrid/Draft{k}"))).map(|(_,d)|d){open=Some(Some(d.0.clone()));}
        if let Some(path)=open{self.extra.editor=Some(path);self.extra.hub_editing=true;}
        true
    }
    /// The listed mod `cb_page_of` on the game's mod page: name, icon, description, maker,
    /// upvotes, code and version, and Add (or Remove once added; "Adding" while it downloads).
    fn refresh_mod_page(&mut self,node:&mut Node){
        use crate::community_mods as cm;
        let p=format!("{BASE}/ContentBrowser/{MOD_PAGE}");
        if self.extra.cb_ody{node.set_active(&p,self.extra.cb_cat_of.is_some());self.refresh_catalog_page(node,&p);return;}
        let code = self.extra.cb_page_of.clone();
        node.set_active(&p, code.is_some());
        let Some(code) = code else { return };
        let (preview, icon) = self.listed_icon(&code);
        let record = self.extra.previews.record(&self.root, &code);
        let listed = self.extra.listing.as_ref().and_then(|r| r.as_ref().ok()).and_then(|l| l.find(&code))
            .or_else(|| self.extra.favourites.mods.get(&code));
        let installed = self.extra.downloads.iter().find(|mod_info| mod_info.code == code);
        let title = listed.map(|m| m.name.as_str())
            .or_else(|| installed.as_ref().map(|m| m.name.as_str()))
            .or_else(|| preview.as_ref().map(|p| p.name.as_str()).filter(|s| !s.is_empty()))
            .unwrap_or(&code);
        let c = format!("{p}/Panel/Content");
        node.set_text(&format!("{p}/Panel/Background/TopInfo/ModNameInput/Text Area/Text"), title);
        let sprite = if icon == MODS_BUTTON_SPRITE && record.is_none() && preview.is_none() { "ModLoadingImage" } else { &icon };
        node.set_sprite(&format!("{c}/ModImage/Thumbnail/Icon"), Some(sprite));
        let desc=match (&preview,&record){
            (Some(p),_)=>p.description.clone(),
            (None,Some(r)) if r.missing=>"Ninja Kiwi's content server no longer has this mod.".to_owned(),
            (None, _) => installed.as_ref().map(|m| m.description.clone()).unwrap_or_else(|| {
                if record.is_some() { "Preview unavailable. You can still try adding this mod.".to_owned() }
                else { "Loading mod preview...".to_owned() }
            }),
        };
        // (What the import had to leave out comes first: official_mods.py lost_note.)
        let desc=match self.rows.iter().find(|r|r.community.as_deref()==Some(code.as_str())).and_then(|r|partly(&r.description)){
            Some(note)=>format!("{note}\n\n{desc}"),None=>desc};
        node.set_text(&format!("{c}/DescriptionColumn/ModDescription/DescriptionInput/Text Area/Text"),&desc);
        // Mod Info (PlayerContentInfo): the maker, the version, the upvotes and the share code.
        let info=format!("{c}/PlayModeStuff/PlayerContentInfo");
        node.set_text(&format!("{info}/AuthorGroup/NameStarGroup/AuthorNameTxt"),listed.map(|m| m.author.as_str()).unwrap_or(""));
        // ModPackageViewModel.RefreshFromPackage: GameEditorHelpers.ModVersionLabel (VX / VXGameX).
        let version=preview.as_ref().filter(|p|!p.version.is_empty()).map(|p|crate::mod_updates::version_label(&p.version,&p.game_version));
        node.set_active(&format!("{info}/VersionTxt"),version.is_some());
        if let Some(v)=&version{node.set_text(&format!("{info}/VersionTxt"),v);}
        let likes = listed.map(|m| cm::count(m.upvotes)).unwrap_or_else(|| "Unknown".to_owned());
        node.set_text(&format!("{info}/LikeGroup/RatingTxt"), &likes);
        node.set_text(&format!("{info}/CodeAndCopy/Code/Text"), &code);
        set_info_insets(node,&format!("{c}/PlayModeStuff/PlayerContentInfo"),true);
        node.set_active(&format!("{c}/ModContent/ContentTitle"),true);
        // Content: what the package changes, as its items' labels (no per-item icons offline).
        let changes=preview.as_ref().map(|p|p.changes.clone()).unwrap_or_default();
        if let Some(t)=node.find(&format!("{c}/ModContent/ModContentPreview/ContentLayout/Template")).cloned(){
            let mut items:Vec<Node>=changes.iter().filter(|(k,_)|!matches!(k.as_str(),"operations"|"rules")).enumerate().map(|(i,(k,n))|{
                let mut it=t.clone();it.name=format!("I{i}");it.active=true;
                let label=match k.as_str(){"rounds"=>"Round sets","knowledge"=>"Knowledge","towers"=>"Towers","bloons"=>"Bloons","heroes"=>"Heroes","powers"=>"Powers",o=>o};
                it.set_text("ItemLbl",&format!("{}: {n}",crate::lang::display(label)));
                it.set_sprite("Icon",Some(match k.as_str(){"towers"=>"000-DartMonkey","bloons"=>"Red","heroes"=>"QuincyIcon","powers"=>"MonkeyBoostIcon","knowledge"=>"KnowledgeIcon",_=>MODS_BUTTON_SPRITE}));
                it
            }).collect();
            items.insert(0,t);
            if let Some(l)=node.find_mut(&format!("{c}/ModContent/ModContentPreview/ContentLayout")){l.children=items;}
        }
        node.set_active(&format!("{c}/ModContent"),changes.iter().any(|(k,_)|!matches!(k.as_str(),"operations"|"rules")));
        // Add / Remove (BindBrowserActions: AddBtn while not added, RemoveBtn once added; ShowAdding
        // makes both non-interactable while it downloads).
        let added = installed.is_some();
        let unavailable = record.as_ref().is_some_and(|r| r.missing);
        let adding=self.extra.community.busy.is_some();
        // PublishedModActions.AddAction by RelationOf: Add, Update (the newer version noted for a
        // download), Select (another version of a downloaded mod); ModPackageView.ShowAddAction
        // @0x180775eb0 reads the keys "Add" / "ModUpdate" / "Select".
        if let Some(p)=&preview{crate::mod_updates::note_live(&self.root,&self.extra.downloads,&code,p);}
        // ("Successfully updated!": the button's UpdatedPopUpPanel, TimedInfoPopup, over Update.)
        let updated=self.extra.updated_at.is_some_and(|t|t.elapsed()<UPDATED_FOR);
        let label=match crate::mod_updates::relation(&self.root,&self.extra.downloads,&code,preview.as_ref()){
            _ if updated=>"Update",
            crate::mod_updates::Relation::Newer=>"Update",crate::mod_updates::Relation::Other=>"Select",_=>"Add"};
        node.set_text(&format!("{c}/ButtonGroup/AddBtn/Text"),label);
        node.set_active(&format!("{c}/ButtonGroup/AddBtn/UpdatedPopUpPanel"),updated);
        if updated{node.set_text(&format!("{c}/ButtonGroup/AddBtn/UpdatedPopUpPanel/PopUpDescription"),&crate::lang::ours("Successfully updated!"));}
        node.set_active(&format!("{c}/ButtonGroup/AddBtn"),(!added && !unavailable)||updated);
        node.set_active(&format!("{c}/ButtonGroup/RemoveBtn"),added&&!updated);
        node.set_active(&format!("{c}/ButtonGroup/AddBtn/UpdateSpinner"),adding&&!added);
        for b in ["AddBtn","RemoveBtn"]{if let Some(n)=node.find_mut(&format!("{c}/ButtonGroup/{b}")){n.alpha=if adding{0.5}else{1.0};}}
        if let Some(panel)=node.find_mut(&format!("{p}/Panel")) {
            panel.children.retain(|c|c.name!="Notice");
            if let Some(msg)=&self.notice {
                let mut n=self.para("Notice",msg,42.0,3000.0);
                place(&mut n,vec2(0.5,0.0),vec2(0.5,0.0),vec2(0.0,14.0),vec2(3000.0,70.0));
                if let Some(t)=&mut n.txt{t.h=2;t.color=BAD;}
                panel.children.push(n);
            }
        }
    }
    /// A catalogue mod's first two screenshots, side by side in the page's content strip
    /// (ModContent); the strip stays hidden for a mod that lists none.
    fn show_screenshots(&mut self,node:&mut Node,c:&str,m:&crate::mod_catalog::CatalogMod){
        const SHOT:Vec2=Vec2::new(748.0,421.0);
        let strip=if c.is_empty(){"ModContent".to_owned()}else{format!("{c}/ModContent")};
        node.set_active(&strip,!m.gallery.is_empty());
        if m.gallery.is_empty(){return;}
        node.set_active(&format!("{strip}/ContentTitle"),false);
        let shots:Vec<Node>=m.gallery.iter().take(2).enumerate().map(|(i,art)|{
            let sprite=self.catalog_art(format!("mod-catalog/{}/g{i}",m.id),art);
            let mut shot=panel(&format!("Shot{i}"),SHOT,WHITE);
            if let Some(img)=&mut shot.img{img.sprite=Some(sprite.unwrap_or_else(||"ModLoadingImage".into()));img.kind=0;img.preserve=true;}
            shot.le_pref=SHOT;
            shot
        }).collect();
        if let Some(l)=node.find_mut(&format!("{strip}/ModContentPreview/ContentLayout")){
            // (The first child is the published page's item template.)
            l.children.truncate(1);
            l.children.extend(shots);
        }
    }
    /// A RustTD6 catalogue mod on the game's mod page: its name, icon, description, maker and
    /// version; Add (Install), Update (a newer version than the installed one) or Remove. No
    /// likes or share code: the catalogue has neither.
    fn refresh_catalog_page(&mut self,node:&mut Node,p:&str){
        use crate::mod_catalog::Standing;
        let Some(id)=self.extra.cb_cat_of.clone() else{return};
        let Some(m)=self.catalog_list_all().into_iter().find(|m|m.id==id) else{self.extra.cb_cat_of=None;node.set_active(p,false);return};
        let c=format!("{p}/Panel/Content");
        node.set_text(&format!("{p}/Panel/Background/TopInfo/ModNameInput/Text Area/Text"),&m.name);
        let icon=m.icon.as_ref().and_then(|a|self.catalog_art(format!("mod-catalog/{}/icon",m.id),a));
        node.set_sprite(&format!("{c}/ModImage/Thumbnail/Icon"),Some(icon.as_deref().unwrap_or(if m.icon.is_some(){"ModLoadingImage"}else{MODS_BUTTON_SPRITE})));
        let mut desc=m.description.clone();
        if !m.tags.is_empty(){desc.push_str(&format!("\n\nTags: {}",m.tags.join(", ")));}
        node.set_text(&format!("{c}/DescriptionColumn/ModDescription/DescriptionInput/Text Area/Text"),&desc);
        let info=format!("{c}/PlayModeStuff/PlayerContentInfo");
        node.set_text(&format!("{info}/AuthorGroup/NameStarGroup/AuthorNameTxt"),&m.author);
        node.set_active(&format!("{info}/VersionTxt"),true);
        node.set_text(&format!("{info}/VersionTxt"),&format!("V{}",m.version));
        for part in ["LikeGroup","CodeAndCopy"]{node.set_active(&format!("{info}/{part}"),false);}
        // (The two insets behind them go too: left in, they are empty boxes.)
        set_info_insets(node,&info,false);
        // The mod's screenshots, in the strip where a published mod shows its content.
        self.show_screenshots(node,&c,&m);
        let standing=crate::mod_catalog::standing(&m,&self.catalog);
        let busy=self.extra.installing.is_some();
        let updated=self.extra.updated_at.is_some_and(|t|t.elapsed()<UPDATED_FOR);
        node.set_text(&format!("{c}/ButtonGroup/AddBtn/Text"),if standing==Standing::Update||updated{"Update"}else{"Add"});
        node.set_active(&format!("{c}/ButtonGroup/AddBtn/UpdatedPopUpPanel"),updated);
        if updated{node.set_text(&format!("{c}/ButtonGroup/AddBtn/UpdatedPopUpPanel/PopUpDescription"),&crate::lang::ours("Successfully updated!"));}
        node.set_active(&format!("{c}/ButtonGroup/AddBtn"),standing!=Standing::Installed||updated);
        node.set_active(&format!("{c}/ButtonGroup/RemoveBtn"),standing==Standing::Installed&&!updated);
        node.set_active(&format!("{c}/ButtonGroup/AddBtn/UpdateSpinner"),busy);
        for b in ["AddBtn","RemoveBtn"]{if let Some(n)=node.find_mut(&format!("{c}/ButtonGroup/{b}")){n.alpha=if busy{0.5}else{1.0};}}
        if let Some(panel)=node.find_mut(&format!("{p}/Panel")){
            panel.children.retain(|c|c.name!="Notice");
            if let Some(msg)=&self.notice{
                let mut n=self.para("Notice",msg,42.0,3000.0);
                place(&mut n,vec2(0.5,0.0),vec2(0.5,0.0),vec2(0.0,14.0),vec2(3000.0,70.0));
                if let Some(t)=&mut n.txt{t.h=2;t.color=BAD;}
                panel.children.push(n);
            }
        }
    }
    /// Clicks on a catalogue mod's page: Add / Update installs (checked against the catalogue's
    /// size and checksum), Remove takes the catalogue's copy away; outside the card closes it.
    fn click_catalog_page(&mut self,node:&mut Node,pointer:Vec2){
        use crate::mod_catalog::Standing;
        let hit=|n:&Node,path:&str|n.rect(path).is_some_and(|r|r.contains(pointer));
        let Some(id)=self.extra.cb_cat_of.clone() else{return};
        let p=format!("{BASE}/ContentBrowser/{MOD_PAGE}");
        if node.rect(&format!("{p}/Panel/Background")).filter(|r|r.w>0.0&&r.h>0.0).is_some_and(|r|!r.contains(pointer)){
            self.extra.cb_cat_of=None;self.notice=None;self.refresh_browser(node);return;
        }
        let c=format!("{p}/Panel/Content");
        let Some(m)=self.catalog_list_all().into_iter().find(|m|m.id==id) else{return};
        let standing=crate::mod_catalog::standing(&m,&self.catalog);
        if self.extra.installing.is_none(){
            if hit(node,&format!("{c}/ButtonGroup/AddBtn"))&&standing!=Standing::Installed{
                if standing==Standing::Update{self.extra.updating=Some(m.id.clone());}
                self.extra.installing=Some(m.id.clone());self.notice=None;self.worker().install(m);
            }else if hit(node,&format!("{c}/ButtonGroup/RemoveBtn"))&&standing==Standing::Installed{
                match crate::mod_catalog::uninstall(&modding::directory(&self.root),&id){
                    Ok(())=>{
                        if self.selected.remove(&id){let mut v:Vec<_>=self.selected.iter().cloned().collect();v.sort();self.pending=Some(v);}
                        self.catalog=Catalog::scan(&modding::directory(&self.root));self.icons_dirty=true;self.load_rows();
                        self.notice=Some(format!("Removed {}.",m.name));
                    }
                    Err(e)=>self.notice=Some(e),
                }
            }
        }
        self.refresh_browser(node);
    }
    /// Clicks while a mod's page shows: Add, Remove, Copy (the code); clicking outside the
    /// card closes it instead of leaving the player trapped on the page.
    fn click_mod_page(&mut self,node:&mut Node,pointer:Vec2){
        let hit=|n:&Node,path:&str|n.rect(path).is_some_and(|r|r.contains(pointer));
        let Some(code)=self.extra.cb_page_of.clone() else{return};
        if node.rect(&format!("{BASE}/ContentBrowser/{MOD_PAGE}/Panel/Background")).filter(|r|r.w>0.0&&r.h>0.0).is_some_and(|r|!r.contains(pointer)) {
            self.extra.cb_page_of=None;
            self.notice=None;
            self.refresh_browser(node);
            return;
        }
        let c=format!("{BASE}/ContentBrowser/{MOD_PAGE}/Panel/Content");
        let adding=self.extra.community.busy.is_some();
        if hit(node,&format!("{c}/ButtonGroup/AddBtn"))&&!adding&&!crate::community_mods::installed(&self.root,&code){
            let root=self.root.clone();
            // (Update / Switch: TakeVersionAsync, the old version goes once this one is here.)
            let preview=self.extra.previews.get(&root,&code);
            let old=crate::mod_updates::replaces(&root,&self.extra.downloads,&code,preview.as_ref());
            self.notice=Some(match self.extra.community.add(&root,code.clone()){
                Ok(())=>{self.extra.taking=old.clone();if old.is_some(){"Updating...".to_owned()}else{format!("Adding {code}...")}}
                Err(e)=>e});
        }else if hit(node,&format!("{c}/ButtonGroup/RemoveBtn"))&&!adding{
            let name=match &self.extra.listing{Some(Ok(l))=>l.find(&code).map_or(code.clone(),|m|m.name.clone()),_=>code.clone()};
            self.remove_download(&code,&name);self.load_rows();
        }else if hit(node,&format!("{c}/PlayModeStuff/PlayerContentInfo/CodeAndCopy/SocialShareBtn")){
            macroquad::miniquad::window::clipboard_set(&code);
            self.notice=Some(format!("Copied {code}."));
        }
        self.refresh_browser(node);
    }
    /// Shows the Content Browser (its Mods tab), or not.
    fn show_browser(&mut self,node:&mut Node){
        if self.extra.cb_card.is_none(){return;}
        // (Already open: keep the page and the challenge that picked it.)
        if !self.extra.cb{self.set_view(node,false);}
        self.extra.cb=true;
        for part in ["JukeboxBg","TopInfo","Playlist","TrackPlayer","ModsIcon","AvailableTracks"]{node.set_active(&format!("{BASE}/{part}"),false);}
        node.set_active(&format!("{BASE}/ContentBrowser"),true);
        // (After a failure, opening it again tries again.)
        self.extra.mods_index.retry();self.chal_index().retry();self.sync_listing();
        self.refresh_browser(node);
    }
    /// The mods list shown: what the chunked index has loaded of the sort (unless an autotest
    /// listed a file).
    fn sync_listing(&mut self){
        if self.extra.listing_file{return;}
        self.extra.listing=crate::community_mods::listing_from(&self.extra.mods_index.pager,self.extra.listing_sort);
    }
    /// How many of a sort's rows a page needs: the page and the one after; for a search one more than loaded until its words
    /// have filled them or the list ends.
    fn rows_wanted(&self,loaded:usize,matching:usize)->usize{
        let page=(self.extra.cb_page+2)*Self::CB_PAGE;
        if self.extra.cb_query.trim().is_empty(){page}else if self.extra.cb_focus||matching>=page{0}else{loaded+1}
    }
    /// The index of the tab shown (Challenges or Maps).
    fn chal_index(&mut self)->&mut crate::community_index::Loader{
        use crate::community_index::{Kind,Loader};
        if self.extra.cb_maps{self.extra.maps_index.get_or_insert_with(||Loader::new(Kind::Maps))}
        else{self.extra.chal_index.get_or_insert_with(||Loader::new(Kind::Challenges))}
    }
    /// The Maps tab while the community maps index isn't there: NK's public lists (nk_maps.rs).
    fn maps_fallback(&self)->bool{
        self.extra.cb_maps&&!self.extra.cb_library&&matches!(self.extra.maps_index.as_ref().map(|i|&i.pager.meta),Some(Some(Err(_))))
    }
    fn shown_index(&self)->&Option<crate::community_index::Loader>{if self.extra.cb_maps{&self.extra.maps_index}else{&self.extra.chal_index}}
    /// The challenges the Challenges tab lists: the sort's loaded rows matching every word of the
    /// search (name, map, code), or on Library the ones opened before (kept on this PC).
    fn chal_list(&self)->Vec<crate::community_index::Item>{
        let mut rows=self.available_items();
        if self.extra.cb_library {
            let q=self.extra.cb_query.to_lowercase();
            let fav=self.extra.favourites.items(self.extra.cb_maps);
            rows.retain(|m|!fav.contains_key(&m.id));
            rows.extend(fav.values().cloned());
            rows.retain(|m|{
                let hay=format!("{} {} {}",m.name,m.map,m.id).to_lowercase();
                q.split_whitespace().all(|word|hay.contains(word))
            });
            rows.sort_by(|a,b|b.created.cmp(&a.created).then(a.name.cmp(&b.name)).then(a.id.cmp(&b.id)));
        }
        rows
    }
    fn available_items(&self)->Vec<crate::community_index::Item>{
        use crate::community_index as ci;
        if self.extra.cb_library&&self.extra.cb_maps{
            // (Maps downloaded here to play: custom_maps' folder.)
            let q=self.extra.cb_query.to_lowercase();
            let mut out:Vec<ci::Item>=std::fs::read_dir(crate::custom_maps::folder(&self.root)).into_iter().flatten().flatten().filter_map(|e|{
                let path=e.path();
                let code=path.file_stem()?.to_string_lossy().into_owned();
                if path.extension()? != "json"||!ci::Kind::Maps.valid_id(&code){return None;}
                let doc=crate::custom_maps::parse_document(&std::fs::read(&path).ok()?).ok()?;
                Some(ci::Item{author:String::new(),creator:String::new(),name:doc["name"].as_str().unwrap_or(&code).chars().take(80).collect(),map:String::new(),created:String::new(),plays:0,upvotes:0,id:code})
            }).filter(|m|q.split_whitespace().all(|t|format!("{} {}",m.name,m.id).to_lowercase().contains(t))).collect();
            out.sort_by(|a,b|a.name.cmp(&b.name));
            return out;
        }
        if self.extra.cb_library{
            let dir=ci::challenge_folder(&self.root);
            return ci::cached_codes(&dir).into_iter().filter_map(|code|{
                let (b,_)=ci::cached(&dir,&code)?;
                let n=|k:&str|b[k].as_u64().unwrap_or(0);
                Some(ci::Item{author:String::new(),creator:b["creator"].as_str().unwrap_or_default().to_owned(),name:b["name"].as_str().unwrap_or(&code).chars().take(80).collect(),map:b["map"].as_str().unwrap_or("").to_owned(),
                    created:String::new(),plays:n("plays"),upvotes:n("upvotes"),id:code})
            }).collect();
        }
        if self.maps_fallback(){
            let q=self.extra.cb_query.to_lowercase();
            return self.extra.nk_maps.rows(ci::SORTS[self.extra.chal_sort].0).iter().filter(|m|{
                let hay=format!("{} {}",m.name,m.id).to_lowercase();q.split_whitespace().all(|t|hay.contains(t))
            }).cloned().collect();
        }
        let Some(index)=self.shown_index() else{return Vec::new()};
        let q=self.extra.cb_query.to_lowercase();
        index.pager.rows(ci::SORTS[self.extra.chal_sort].0).into_iter().filter(|m|{
            let hay=format!("{} {} {}",m.name,m.map,m.id).to_lowercase();
            q.split_whitespace().all(|t|hay.contains(t))
        }).cloned().collect()
    }
    /// A map's Play: its document (custom_maps::download, one request unless kept) on a worker,
    /// then the game on the map it names with the difficulty and mode it sets (poll_community).
    fn play_map(&mut self,code:&str){
        if self.extra.map_job.is_some(){return;}
        self.notice=None;
        if !crate::community_index::Kind::Maps.valid_id(code){self.notice=Some("A map code is letters and digits.".into());return;}
        let (tx,rx)=std::sync::mpsc::channel();
        let (root,c)=(self.root.clone(),code.to_owned());
        std::thread::spawn(move||{let _=tx.send(crate::custom_maps::download(&root,&c));});
        self.extra.map_job=Some((code.to_ascii_uppercase(),rx));
    }
    /// A map downloaded for Play: its code, for the frontend to open the difficulty and mode choice on.
    pub fn take_map_request(&mut self)->Option<String>{self.extra.map_choice.take()}
    /// Opens a challenge's rules (and starts it when `play`): its kept copy, else one request to
    /// NK's Open Data (community_index::ChallengeFetch paces them).
    fn open_challenge(&mut self,code:&str,play:bool){
        if !crate::community_index::Kind::Challenges.valid_id(code){return;}
        self.extra.chal_open=Some(code.to_owned());self.extra.chal_play=play;self.extra.chal_error=None;self.extra.chal_body=None;
        let root=self.root.clone();
        if let Some(r)=self.extra.chal_fetch.request(&root,code){self.got_challenge(code,r);}
    }
    fn got_challenge(&mut self,code:&str,r:Result<serde_json::Value,String>){
        if self.extra.chal_open.as_deref()!=Some(code){return;}
        let ok=r.is_ok();
        self.extra.chal_body=Some(r);
        if ok&&std::mem::take(&mut self.extra.chal_play){self.play_challenge();}
        self.extra.chal_play=false;
    }
    /// Play: the open challenge's rules as RustTD6's (community_index::plan), for the frontend to
    /// start; else why not, on its rules screen.
    fn play_challenge(&mut self){
        let Some(Ok(body))=&self.extra.chal_body else{return};
        let maps:Vec<String>=map_sprites(&self.root).into_iter().map(|(id,_)|id).collect();
        match crate::community_index::plan(body,&maps){
            Ok(p)=>{self.extra.play=Some(Some((p,self.extra.chal_open.clone().unwrap_or_default())));self.extra.chal_error=None;}
            Err(e)=>self.extra.chal_error=Some(e),
        }
    }
    /// The Challenges tab: a page of challenge cards (ContentBrowserChallengePanel: name, map,
    /// upvotes, Play), its pages, and the open challenge's rules.
    fn refresh_challenges(&mut self,node:&mut Node){
        use crate::community_index as ci;
        // (The Maps tab's own card, ContentBrowser.mapPanelTemplate, when setup extracted it; else the challenge's.)
        let Some(template)=(if self.extra.cb_maps{self.extra.map_card.clone().or_else(||self.extra.chal_card.clone())}else{self.extra.chal_card.clone()}) else{return};
        let c=format!("{BASE}/ContentBrowser/Container");let vl=format!("{c}/CenterGroup/VerticalLayout");
        let sort=ci::SORTS[self.extra.chal_sort].0;
        let list=self.chal_list();
        let searching=!self.extra.cb_query.trim().is_empty()&&!self.extra.cb_focus;
        let (count,pending,error)=if self.maps_fallback(){
            let sort=ci::SORTS[self.extra.chal_sort].0;
            let have=self.extra.nk_maps.rows(sort).len();
            (have+if self.extra.nk_maps.more(sort){Self::CB_PAGE}else{0},self.extra.nk_maps.pending()||self.extra.nk_maps.more(sort),self.extra.nk_maps.error(sort).map(str::to_owned))
        }else{match self.shown_index(){
            Some(i)=>(i.pager.count(sort),i.pager.pending(sort,if searching{i.pager.rows(sort).len()+1}else{(self.extra.cb_page+1)*Self::CB_PAGE}),i.pager.error(sort).map(|e|e.to_string())),
            None=>(0,true,None),
        }};
        let listed=if self.extra.cb_library||!self.extra.cb_query.trim().is_empty(){0}else{count};
        let pages=list.len().max(listed).div_ceil(Self::CB_PAGE).max(1);
        // (Until the index has answered the page asked for stays: the autotest switch, or a page
        // the list is still loading.)
        let pages=if count==0&&pending{pages.max(self.extra.cb_page+1)}else{pages};
        self.extra.cb_page=self.extra.cb_page.min(pages-1);
        let at=self.extra.cb_page*Self::CB_PAGE;
        let maps=map_sprites(&self.root);
        let busy=self.extra.chal_fetch.pending().map(str::to_owned);
        let saved=self.saved_challenge();
        let mut cards=Vec::new();
        for (k,m) in list.iter().enumerate().skip(at).take(Self::CB_PAGE){
            let mut card=template.clone();card.name=format!("Card{k}");card.active=true;
            let b="Background";
            card.set_text(&format!("{b}/ChalNameTxt"),&m.name);
            // (The map's map select art, as ChallengePanel shows the challenge's map.)
            // (A map that isn't in the map list, the Challenge Editor's own base map: its map select art by name, as NK's mapURL names it.)
            let sprite=maps.iter().find(|(id,_)|id.eq_ignore_ascii_case(&m.map)).and_then(|(_,s)|s.clone())
                .or_else(||(maps.iter().any(|(id,_)|id.eq_ignore_ascii_case(&m.map))||m.map=="BaseEditorMap").then(||format!("MapSelect{}Button",m.map)));
            // (A map that isn't in the map list is a custom one: the Challenge Editor's base map art.)
            let sprite=sprite.or_else(||Some("MapSelectBaseEditorMapButton".to_owned()));
            card.set_sprite(&format!("{b}/MapGroup/MapMask/MapImg"),sprite.as_deref());
            // (The map card's MapImg is tinted dark blue until its thumbnail loads, MapPanel.LoadMapThumbnailAsync:
            // a Maps card shows that tint and the spinner until its preview is in.)
            if self.extra.cb_maps&&self.extra.map_card.is_some(){
                card.set_sprite(&format!("{b}/MapGroup/MapMask/MapImg"),None);
            }
            for part in ["MapGroup/MapMask/MapLoadingSpinner","MapGroup/CompletedImg","MapGroup/Modded","OldChallengePanel","LeftSideIcons/Featured","LeftSideIcons/DeleteButton","RightSideIcons/AccoladeDisplay",
                         "CreatorGroup/CustomBanner","CreatorGroup/AvatarImg","CreatorGroup/AvatarFrame"]{
                card.set_active(&format!("{b}/{part}"),false);
            }
            // (The maker, their pictures and the win rate come from Ninja Kiwi per card as it is
            // shown (card_info.rs); until then the game's empty placeholders: no name, no pictures.)
            let maps_tab=self.extra.cb_maps;
            let info=crate::card_info::info_with_creator(&self.root,&m.id,maps_tab,&m.creator);
            card.set_text(&format!("{b}/CreatorGroup/AuthorNameTxt"),info.creator.as_deref().unwrap_or(""));
            for (part,path,fallback) in [("CreatorGroup/AvatarImg",&info.avatar,&info.avatar_sprite),("CreatorGroup/CustomBanner",&info.banner,&info.banner_sprite)]{
                // (The downloaded picture once it is in; until then, or when NK has none, the game's own sprite.)
                let down=path.as_ref().map(|p|crate::card_info::sprite_name(p));
                let name=match &down{Some(n) if self.extra.art_ready.contains(n)=>Some(n.clone()),_=>fallback.clone()};
                if let (Some(n),Some(p))=(&down,path)&& !self.extra.art_ready.contains(n)&&self.extra.art_asked.insert(n.clone()){self.extra.art_new.push((n.clone(),p.clone()));}
                let Some(name)=name.filter(|_|info.creator.is_some())else{continue};
                let target=if part.ends_with("AvatarImg"){part.to_owned()}else{format!("{part}/Image")};
                card.set_active(&format!("{b}/{part}"),true);
                if part.ends_with("AvatarImg"){card.set_active(&format!("{b}/CreatorGroup/AvatarFrame"),true);card.set_active(&format!("{b}/CreatorGroup/AvatarImg/Verified"),false);card.set_active(&format!("{b}/CreatorGroup/AvatarImg/FollowingImg"),false);}
                card.set_sprite(&format!("{b}/{target}"),Some(&name));
                if let Some(img)=card.find_mut(&format!("{b}/{target}")).and_then(|n|n.img.as_mut()){img.preserve=true;}
            }
            if maps_tab&&self.extra.map_card.is_some()&&info.map_image.is_none()&&!self.extra.card_fetch.preview_unavailable(&m.id){
                card.set_active(&format!("{b}/MapGroup/MapMask/MapLoadingSpinner"),true);
                if let Some(n)=card.find_mut(&format!("{b}/MapGroup/MapMask/MapLoadingSpinner")){n.spin_rate= -270.0;}
            }
            // (A map's own preview once fetched; until then the editor's art stands in.)
            if let Some(path)=&info.map_image{
                let name=crate::card_info::sprite_name(path);
                if self.extra.art_ready.contains(&name){
                    card.set_sprite(&format!("{b}/MapGroup/MapMask/MapImg"),Some(&name));
                    card.set_img_color(&format!("{b}/MapGroup/MapMask/MapImg"),WHITE);
                    card.set_active(&format!("{b}/MapGroup/MapMask/MapLoadingSpinner"),false);
                }
                else if self.extra.art_asked.insert(name.clone()){self.extra.art_new.push((name,path.clone()));}
            }
            card.set_text(&format!("{b}/SecondaryActions/WinPercTxt"),&info.win_percent());
            let known=info.plays>0||(!maps_tab&&cached_known(&self.root,&m.id));
            card.set_active(&format!("{b}/SecondaryActions/WinPercTxt"),known);
            card.set_active(&format!("{b}/SecondaryActions/TrophyImgTgl"),known);
            card.set_active(&format!("{b}/SecondaryActions/LikeToggle/Background/Checkmark"),false);card.set_active(&format!("{b}/SecondaryActions/FavouriteToggle/Background/Checkmark"),self.extra.favourites.items(maps_tab).contains_key(&m.id));
            let likes = if maps_tab && !info.upvotes_known && m.upvotes == 0 {
                "\u{2014}".to_owned()
            } else {
                crate::community_mods::count(if maps_tab { info.upvotes.max(m.upvotes) } else { m.upvotes })
            };
            card.set_text(&format!("{b}/SecondaryActions/RatingTxt"), &likes);
            let loading=if maps_tab{self.extra.map_job.as_ref().is_some_and(|(c,_)|c==&m.id)}else{busy.as_deref()==Some(m.id.as_str())&&self.extra.chal_play};
            // (ChallengeBrowserPanelPlayButton.SetState: the saved one's is Continue.)
            let cont=!maps_tab&&saved.as_deref()==Some(m.id.as_str());
            for (p,on) in [("ContinueBtn",cont&&!loading),("ReplayBtn",false),("PlayBtn",!loading&&!cont),("LoadingIcon",loading)]{card.set_active(&format!("PlayButton/{p}"),on);}
            if let Some(n)=card.find_mut("PlayButton/LoadingIcon"){n.spin_rate= -270.0;}
            cards.push(card);
        }
        let none=cards.is_empty();
        if let Some(g)=node.find_mut(&format!("{vl}/ScrollArea/Viewport/GridLayoutGroup")){g.children=cards;g.rt.scale=Vec2::splat(CB_SCALE);}
        let loading=none&&!self.extra.cb_library&&pending&&(searching||at<listed||self.shown_index().as_ref().is_none_or(|i|i.pager.meta.is_none()));
        node.set_active(&format!("{vl}/ScrollArea/SearchingImg"),loading);
        let maps=self.extra.cb_maps;
        let nothing=if loading||!none{None}else if let Some(e)=error.filter(|_|!self.extra.cb_library){
            Some(if maps{format!("The community maps couldn't be loaded ({e}). A map's code still plays it.")}
                else{format!("The community challenges couldn't be loaded ({e}). A challenge's code still opens it.")})
        }else if self.extra.cb_library{Some(if maps{"No maps downloaded yet. Pick one in Content Browser, or type its code."}else{"No challenges opened yet. Pick one in Content Browser, or type its code."}.to_owned())}
        else{Some("No data found.".to_owned())};
        node.set_active(&format!("{vl}/ScrollArea/FoundNothingTxt"),nothing.is_some());
        if let Some(t)=&nothing{node.set_text(&format!("{vl}/ScrollArea/FoundNothingTxt"),t);}
        node.set_text(&format!("{c}/Pagination/PageTxt"),&page_x_of_y(self.extra.cb_page+1,pages));
        page_arrow(node,&format!("{c}/Pagination/PreviousPageBtn"),self.extra.cb_page>0);
        page_arrow(node,&format!("{c}/Pagination/NextPageBtn"),self.extra.cb_page+1<pages);
        self.browser_notice(node,none);
        node.set_active(&format!("{BASE}/ContentBrowser/{MOD_PAGE}"),false);
        self.refresh_rules(node);
    }
    /// The open challenge's rules (ChallengeRulesScreen filled as event_details does a boss's),
    /// its name, a line with its mode, map, counts and code (or why it can't load / play), and Play.
    fn refresh_rules(&mut self,node:&mut Node){
        let r=format!("{BASE}/ContentBrowser/{CHAL_RULES}");
        let open=self.extra.chal_rules&&self.extra.chal_open.is_some();
        node.set_active(&r,open);
        let Some(code)=self.extra.chal_open.clone() else{return};
        if !open{return;}
        let base=format!("{r}/Content");
        let ok=matches!(self.extra.chal_body,Some(Ok(_)));
        for part in ["Towers","StartingRules","ModifiersScroll","RightPanel"]{node.set_active(&format!("{base}/{part}"),ok);}
        let listed=self.extra.chal_index.as_ref().and_then(|i|i.pager.find(&code)).map(|m|m.name.clone());
        let (title,line)=match &self.extra.chal_body{
            Some(Ok(body))=>{
                let view=rules_view(body);
                let root=self.root.clone();
                self.extra.rules_detail.get_or_insert_with(||super::event_details::Detail::new(&root,"community")).fill(node,&base,&view);
                let detail=self.extra.rules_detail.as_ref();
                let names=|key:&str,fallback:&str|detail.map(|d|d.text(key,fallback).to_owned()).unwrap_or_else(||fallback.to_owned());
                let mut line=format!("{} \u{2022} {}",crate::community_index::details_line_with(body,&names),crate::lang::ours_fmt("Code {0}",&[&code]));
                // (The card's own fields: the maker, plays and win rate.)
                let info=crate::card_info::info(&root,&code,false);
                if let Some(c)=&info.creator{line=format!("{} \u{2022} {line}",crate::lang::ours_fmt("By {0}",&[c]));}
                if let Some(e)=&self.extra.chal_error{line=e.clone();}
                (body["name"].as_str().map(str::to_owned).or(listed).unwrap_or_else(||code.clone()),line)
            }
            Some(Err(e))=>(listed.unwrap_or_else(||code.clone()),e.clone()),
            None if crate::official_mods::running()=>(listed.unwrap_or_else(||code.clone()),format!("Importing this challenge's mods... {} s",crate::official_mods::progress().1)),
            None=>(listed.unwrap_or_else(||code.clone()),format!("Loading {code}'s rules from Ninja Kiwi...")),
        };
        node.set_text(&format!("{base}/TopInfo/Title"),&title);
        node.set_text(&format!("{base}/ChallengeInfo"),&line);
        let bad=matches!(self.extra.chal_body,Some(Err(_)))||self.extra.chal_error.is_some();
        if let Some(t)=node.find_mut(&format!("{base}/ChallengeInfo")).and_then(|n|n.txt.as_mut()){t.color=if bad{Color::from_rgba(255,110,90,255)}else{WHITE};}
        let waiting=self.extra.chal_fetch.pending()==Some(code.as_str());
        let p=format!("{base}/PlayChallenge");
        node.set_active(&format!("{p}/LoadingIcon"),waiting);
        node.set_active(&format!("{p}/PlayBtn"),!waiting);
        if let Some(n)=node.find_mut(&p){n.alpha=if ok{1.0}else{0.5};}
        node.set_active(&format!("{base}/ContinueChallenge"),self.saved_challenge().as_deref()==Some(code.as_str()));
    }
    /// Clicks while a challenge's rules show: Play; the rest is under its click blocker.
    fn click_rules(&mut self,node:&mut Node,pointer:Vec2){
        let hit=|n:&Node,path:&str|n.rect(path).is_some_and(|r|r.contains(pointer));
        if node.find(&format!("{BASE}/ContentBrowser/{CHAL_RULES}/Content/ContinueChallenge")).is_some_and(|n|n.active)&&hit(node,&format!("{BASE}/ContentBrowser/{CHAL_RULES}/Content/ContinueChallenge")){
            self.extra.play=Some(None);
        }else if hit(node,&format!("{BASE}/ContentBrowser/{CHAL_RULES}/Content/PlayChallenge")){
            match &self.extra.chal_body{
                Some(Ok(_))=>self.play_challenge(),
                // (After a failure, Play asks again; the fetcher keeps NK's pace.)
                Some(Err(_))=>if let Some(code)=self.extra.chal_open.clone(){self.open_challenge(&code,true);},
                None=>self.extra.chal_play=true,
            }
        }else if node.rect(&format!("{BASE}/ContentBrowser/{CHAL_RULES}/Content")).filter(|r|r.w>0.0&&r.h>0.0).is_some_and(|r|!r.contains(pointer)){
            self.extra.chal_open=None;self.extra.chal_play=false;self.extra.chal_body=None;self.extra.chal_error=None;
        }
        self.refresh_browser(node);
    }
    /// Content Browser cards shown per page (4 x 2 of its 910-unit panels).
    const CB_PAGE:usize=8;
    /// The listed mods the Content Browser shows (Library: the ones added here), in its order.
    fn browser_list(&self)->Vec<crate::community_mods::Listed>{
        use crate::community_mods as cm;
        let listing=self.extra.listing.as_ref().and_then(|r|r.as_ref().ok());
        if !self.extra.cb_library {
            return listing.map(|l|cm::view(l,&self.extra.cb_query,self.extra.listing_sort).into_iter().cloned().collect()).unwrap_or_default();
        }
        // Installed mods can be outside the currently loaded index or absent from it.
        let mut by_code=self.extra.favourites.mods.clone();
        for local in &self.extra.downloads {
            by_code.entry(local.code.clone()).or_insert_with(||cm::Listed {
                id:local.code.clone(),name:local.name.clone(),game_version:local.game_version.clone(),..Default::default()
            });
        }
        for (code,m) in &mut by_code {
            if let Some(current)=listing.and_then(|l|l.find(code)){*m=current.clone();}
        }
        let local=cm::Listing{community_version:1,mods:by_code.into_values().collect(),listed:None,known:vec![],updated:None,total:None};
        cm::view(&local,&self.extra.cb_query,self.extra.listing_sort).into_iter().cloned().collect()
    }
    fn save_heart(&mut self,node:&mut Node,result:std::io::Result<()>) {
        if let Err(e)=result {
            self.extra.favourites=favourites::Favourites::load(&self.root);
            self.notice=Some(format!("Could not save favourite ({e})"));
        }
        self.refresh_browser(node);
    }
    /// Writes the Content Browser's state into its nodes: tabs, filter, cards, details.
    fn refresh_browser(&mut self,node:&mut Node){
        use crate::community_mods as cm;
        let Some(template)=self.extra.cb_card.clone() else{return};
        let c=format!("{BASE}/ContentBrowser/Container");let vl=format!("{c}/CenterGroup/VerticalLayout");
        // The tabs (Content Browser / Library) and the Mods filter, selected as the game shows them.
        for (tab,on) in [("ContentBrowserTab",!self.extra.cb_library),("LibraryTab",self.extra.cb_library)]{
            node.set_active(&format!("{c}/TopTabs/{tab}/BgSelected"),on);node.set_active(&format!("{c}/TopTabs/{tab}/Bg"),!on);
        }
        let ody=self.extra.cb_ody;let chal=self.extra.cb_chal&&!ody;let maps=self.extra.cb_maps&&chal;
        for (tab,on) in [("ChallengesTog",chal&&!maps),("OdysseysTog",ody),("MapsTog",maps),("ModsTog",!chal&&!ody)]{
            node.set_active(&format!("{vl}/FiltersBar/FiltersLayout/{tab}/BgSelected"),on);
            node.set_active(&format!("{vl}/FiltersBar/FiltersLayout/{tab}/Bg"),!on);
        }
        // Search: the game's "Search/Mod Code..." field (a 7-letter code adds that mod, or opens
        // that challenge).
        let q=&self.extra.cb_query;
        node.set_active(&format!("{vl}/SearchBar/SearchPanel/SearchField/Text Area/SearchPlaceholder"),q.is_empty()&&!self.extra.cb_focus);
        let (key,english)=if maps{("MapSearch","Search/Map Code...")}else if chal{("ChallengeSearch","Search/Challenge Code...")}else{("ModSearch","Search/Mod Code...")};
        node.set_text(&format!("{vl}/SearchBar/SearchPanel/SearchField/Text Area/SearchPlaceholder"),&crate::uitree::game_text(key).unwrap_or_else(||english.into()));
        node.set_text(&format!("{vl}/SearchBar/SearchPanel/SearchField/Text Area/SearchText"),&if self.extra.cb_focus{format!("{q}|")}else{q.clone()});
        // Sort (the flavor dropdown): its label; a press moves to the next.
        let label=if chal{crate::community_index::SORTS[self.extra.chal_sort].1}else{cm::Sort::ALL.iter().find(|(s,_,_)|*s==self.extra.listing_sort).map_or("",|(_,_,l)|*l)};
        node.set_text(&format!("{c}/FlavorDropdown/Text"),&crate::lang::ours(label));
        if let Some(t)=node.find_mut(&format!("{c}/FlavorDropdown/Text")).and_then(|n|n.txt.as_mut()){t.size=72.0;t.max=72.0;t.min=36.0;t.auto=true;}
        // (Create opens the Creator Hub on the Mods tab; challenges aren't made here.)
        // (ContentBrowser.UpdateContinueButton 58.2 @0x180ca9200: Continue for the last challenge played, while it is saved.)
        let cont=chal&&!maps&&self.saved_challenge().is_some();
        node.set_active(&format!("{c}/ButtonsGroup"),(!chal&&!ody)||cont);node.set_active(&format!("{c}/ButtonsGroup/CreateBtn"),!chal);
        node.set_active(&format!("{c}/ButtonsGroup/ContinueBtn"),cont);
        // (The Odysseys tab is RustTD6's own mods: Odysseys aren't in RustTD6; owner, 2026-12-23.)
        node.set_text(&format!("{vl}/FiltersBar/FiltersLayout/OdysseysTog/Title"),"RustTD6 Mods");
        node.set_active(&format!("{c}/FlavorDropdown"),!ody);
        if ody{self.refresh_catalog_cards(node,&template,&c,&vl);return;}
        if chal{self.refresh_challenges(node);return;}
        node.set_active(&format!("{BASE}/ContentBrowser/{CHAL_RULES}"),false);
        let list=self.browser_list();
        // (The whole sort pages on while the rest of its chunks are still to load.)
        let listed=match &self.extra.listing{Some(Ok(l)) if !self.extra.cb_library&&self.extra.cb_query.trim().is_empty()=>l.listed.unwrap_or(0) as usize,_=>0};
        let pages=list.len().max(listed).div_ceil(Self::CB_PAGE).max(1);
        let pages=if self.extra.listing.is_none(){pages.max(self.extra.cb_page+1)}else{pages};
        self.extra.cb_page=self.extra.cb_page.min(pages-1);
        let at=self.extra.cb_page*Self::CB_PAGE;
        let added:HashSet<_>=self.extra.downloads.iter().map(|d|d.code.as_str()).collect();
        let mut cards=Vec::new();
        for (k,m) in list.iter().enumerate().skip(at).take(Self::CB_PAGE){
            let mut card=template.clone();card.name=format!("Card{k}");card.active=true;
            let (preview,icon)=self.listed_icon(&m.id);
            let ready=icon!=MODS_BUTTON_SPRITE;
            let tried=preview.is_some() || self.extra.previews.record(&self.root,&m.id).is_some();
            let b="Background";
            card.set_text(&format!("{b}/ChalNameTxt"),&m.name);
            card.set_sprite(&format!("{b}/MapGroup/MapMask/MapImg"),Some(if ready||tried{icon.as_str()}else{"ModLoadingImage"}));
            if let Some(img)=card.find_mut(&format!("{b}/MapGroup/MapMask/MapImg")).and_then(|n|n.img.as_mut()){img.preserve=true;}
            card.set_active(&format!("{b}/MapGroup/MapMask/MapLoadingSpinner"),!ready&&!tried);
            if let Some(n)=card.find_mut(&format!("{b}/MapGroup/MapMask/MapLoadingSpinner")){n.spin_rate= -270.0;}
            // ModPanel.ShowVersionState: NoteLiveVersion, then UpdateAvailablePip for a downloaded
            // mod's newer version and InstalledIcon for the downloaded version (RelationOf 2 / 1).
            if let Some(p)=&preview{crate::mod_updates::note_live(&self.root,&self.extra.downloads,&m.id,p);}
            let relation=crate::mod_updates::relation(&self.root,&self.extra.downloads,&m.id,preview.as_ref());
            card.set_active(&format!("{b}/MapGroup/ModInfo/UpdateAvailablePip"),relation==crate::mod_updates::Relation::Newer);
            card.set_active(&format!("{b}/MapGroup/ModInfo/InstalledIcon"),added.contains(m.id.as_str()));
            // Some index rows have no public creator. Keep the share code useful offline.
            // (The game's card has no version; it shows on the mod's page.)
            let byline = if m.author.is_empty() { m.id.as_str() } else { &m.author };
            let footer = byline.to_owned();
            if let Some(line) = card.find_mut("Background/CreatorGroup/AuthorNameTxt") {
                place(line, Vec2::splat(0.5), Vec2::splat(0.5), Vec2::ZERO, vec2(802.0, 105.0));
                if let Some(t) = &mut line.txt {
                    t.text = footer;
                    t.auto = true;
                    t.min = 30.0;
                    t.max = 54.0;
                    t.wrap = false;
                }
            }
            for part in ["CreatorGroup/CustomBanner","CreatorGroup/AvatarImg","CreatorGroup/AvatarFrame"]{card.set_active(&format!("{b}/{part}"),false);}
            card.set_active(&format!("{b}/SecondaryActions/LikeToggle/Background/Checkmark"),false);card.set_active(&format!("{b}/SecondaryActions/FavouriteToggle/Background/Checkmark"),self.extra.favourites.mods.contains_key(&m.id));
            // (An added mod the loaded list doesn't have: its upvotes aren't known.)
            let likes=if m.upvotes==0&&m.created.is_empty(){"-".to_owned()}else{cm::count(m.upvotes)};
            card.set_text(&format!("{b}/SecondaryActions/RatingTxt"),&likes);
            cards.push(card);
        }
        let shown_none=cards.is_empty();
        if let Some(g)=node.find_mut(&format!("{vl}/ScrollArea/Viewport/GridLayoutGroup")){g.children=cards;g.rt.scale=Vec2::splat(CB_SCALE);}
        let loading=!self.extra.cb_library&&self.extra.listing.is_none()||(shown_none&&at<listed&&self.extra.mods_index.pager.pending(self.extra.listing_sort.key(),at+1))
            ||(shown_none&&!self.extra.cb_library&&!self.extra.listing_file&&!self.extra.cb_focus&&!self.extra.cb_query.trim().is_empty()&&{let (p,k)=(&self.extra.mods_index.pager,self.extra.listing_sort.key());p.pending(k,p.rows(k).len()+1)});
        node.set_active(&format!("{vl}/ScrollArea/SearchingImg"),loading);
        let nothing=match &self.extra.listing{
            _ if self.extra.cb_library&&list.is_empty()=>Some("No mods added yet. Pick one in Content Browser, or type its code.".to_owned()),
            _ if self.extra.cb_library=>None,
            Some(Err(e))=>Some(format!("The community list couldn't be loaded ({e}). A mod's code still adds it.")),
            Some(Ok(_)) if list.is_empty()&&!loading=>Some(if self.extra.cb_library{"No mods added yet. Pick one in Content Browser, or type its code.".to_owned()}else{"No data found.".to_owned()}),
            // (A page past what loaded, whose chunk failed.)
            Some(Ok(_)) if shown_none&&!loading=>self.extra.mods_index.pager.error(self.extra.listing_sort.key()).map(|e|format!("This page couldn't be loaded ({e}). Press Refresh to try again.")),
            _=>None};
        node.set_active(&format!("{vl}/ScrollArea/FoundNothingTxt"),nothing.is_some());
        if let Some(t)=&nothing{node.set_text(&format!("{vl}/ScrollArea/FoundNothingTxt"),t);}
        node.set_text(&format!("{c}/Pagination/PageTxt"),&page_x_of_y(self.extra.cb_page+1,pages));
        page_arrow(node,&format!("{c}/Pagination/PreviousPageBtn"),self.extra.cb_page>0);
        page_arrow(node,&format!("{c}/Pagination/NextPageBtn"),self.extra.cb_page+1<pages);
        self.browser_notice(node,list.is_empty());
        self.refresh_mod_page(node);
    }
    /// A message of the browser: in the empty list's place, or under the cards.
    fn browser_notice(&self,node:&mut Node,empty:bool){
        let c=format!("{BASE}/ContentBrowser/Container");let t=format!("{c}/CenterGroup/VerticalLayout/ScrollArea/FoundNothingTxt");
        if let Some(n)=&self.notice{node.set_text(&t,n);node.set_active(&t,empty);}
        if let Some(cont)=node.find_mut(&c) {
            cont.children.retain(|x|x.name!="Notice");
            if let Some(msg)=&self.notice
                && !empty && self.extra.cb_page_of.is_none() {
                    let mut n=self.para("Notice",msg,40.0,1260.0);
                    place(&mut n,vec2(0.0,0.0),vec2(0.0,0.0),vec2(55.0,64.0),vec2(1260.0,110.0));
                    if let Some(t)=&mut n.txt{t.h=1;t.color=BAD;}
                    cont.children.push(n);
                }
        }
    }
    /// The RustTD6 Mods tab: the online catalogue's mods as the Mods tab's cards (Library: the ones
    /// installed), an installed one marked so and one with a newer version with its update pip;
    /// a card opens the game's mod page. No likes, favourites or sorts: the catalogue has none.
    fn catalog_list_all(&self)->Vec<crate::mod_catalog::CatalogMod>{
        match &self.extra.index{Some(Ok(i))=>i.mods.clone(),_=>Vec::new()}
    }
    fn catalog_list(&self)->Vec<crate::mod_catalog::CatalogMod>{
        let Some(Ok(index))=&self.extra.index else{return Vec::new()};
        let query=self.extra.cb_query.to_lowercase();
        index.mods.iter().filter(|m|{
            let hay=format!("{} {} {} {} {}",m.name,m.id,m.author,m.description,m.tags.join(" ")).to_lowercase();
            query.split_whitespace().all(|t|hay.contains(t))
                &&(!self.extra.cb_library||crate::mod_catalog::standing(m,&self.catalog)!=crate::mod_catalog::Standing::NotInstalled)
        }).cloned().collect()
    }
    fn refresh_catalog_cards(&mut self,node:&mut Node,template:&Node,c:&str,vl:&str){
        use crate::mod_catalog::Standing;
        if self.extra.index.is_none()&&!self.extra.fetching{self.fetch_index();}
        node.set_active(&format!("{BASE}/ContentBrowser/{CHAL_RULES}"),false);
        node.set_active(&format!("{c}/ButtonsGroup"),true);node.set_active(&format!("{c}/ButtonsGroup/CreateBtn"),true);
        let list=self.catalog_list();
        let pages=list.len().div_ceil(Self::CB_PAGE).max(1);
        self.extra.cb_page=self.extra.cb_page.min(pages-1);
        let at=self.extra.cb_page*Self::CB_PAGE;
        let mut cards=Vec::new();
        for (k,m) in list.iter().enumerate().skip(at).take(Self::CB_PAGE){
            let mut card=template.clone();card.name=format!("Card{k}");card.active=true;
            let icon=m.icon.as_ref().and_then(|a|self.catalog_art(format!("mod-catalog/{}/icon",m.id),a));
            let b="Background";
            card.set_text(&format!("{b}/ChalNameTxt"),&m.name);
            card.set_sprite(&format!("{b}/MapGroup/MapMask/MapImg"),Some(icon.as_deref().unwrap_or(if m.icon.is_some(){"ModLoadingImage"}else{MODS_BUTTON_SPRITE})));
            if let Some(img)=card.find_mut(&format!("{b}/MapGroup/MapMask/MapImg")).and_then(|n|n.img.as_mut()){img.preserve=true;}
            card.set_active(&format!("{b}/MapGroup/MapMask/MapLoadingSpinner"),icon.is_none()&&m.icon.is_some());
            if let Some(n)=card.find_mut(&format!("{b}/MapGroup/MapMask/MapLoadingSpinner")){n.spin_rate= -270.0;}
            let standing=crate::mod_catalog::standing(m,&self.catalog);
            card.set_active(&format!("{b}/MapGroup/ModInfo/UpdateAvailablePip"),standing==Standing::Update);
            card.set_active(&format!("{b}/MapGroup/ModInfo/InstalledIcon"),standing!=Standing::NotInstalled);
            if let Some(line)=card.find_mut("Background/CreatorGroup/AuthorNameTxt"){
                place(line,Vec2::splat(0.5),Vec2::splat(0.5),Vec2::ZERO,vec2(802.0,105.0));
                if let Some(t)=&mut line.txt{t.text=if m.author.is_empty(){format!("v{}",m.version)}else{m.author.clone()};t.auto=true;t.min=30.0;t.max=54.0;t.wrap=false;}
            }
            for part in ["CreatorGroup/CustomBanner","CreatorGroup/AvatarImg","CreatorGroup/AvatarFrame","SecondaryActions"]{card.set_active(&format!("{b}/{part}"),false);}
            cards.push(card);
        }
        let shown_none=cards.is_empty();
        if let Some(g)=node.find_mut(&format!("{vl}/ScrollArea/Viewport/GridLayoutGroup")){g.children=cards;g.rt.scale=Vec2::splat(CB_SCALE);}
        node.set_active(&format!("{vl}/ScrollArea/SearchingImg"),self.extra.fetching);
        let nothing=match &self.extra.index{
            Some(Err(e))=>Some(format!("The mod catalogue couldn't be loaded: {e}\nYour installed mods still work. Press Refresh to try again.")),
            Some(Ok(_)) if shown_none&&self.extra.cb_library=>Some("No RustTD6 mods installed yet. Pick one in Content Browser.".to_owned()),
            Some(Ok(_)) if shown_none&&self.extra.cb_query.trim().is_empty()=>Some(crate::lang::ours("The catalogue has no mods for this version yet.")),
            Some(Ok(_)) if shown_none=>Some("No data found.".to_owned()),
            _=>None};
        node.set_active(&format!("{vl}/ScrollArea/FoundNothingTxt"),nothing.is_some());
        if let Some(t)=&nothing{node.set_text(&format!("{vl}/ScrollArea/FoundNothingTxt"),t);}
        node.set_text(&format!("{c}/Pagination/PageTxt"),&page_x_of_y(self.extra.cb_page+1,pages));
        page_arrow(node,&format!("{c}/Pagination/PreviousPageBtn"),self.extra.cb_page>0);
        page_arrow(node,&format!("{c}/Pagination/NextPageBtn"),self.extra.cb_page+1<pages);
        self.browser_notice(node,shown_none);
        self.refresh_mod_page(node);
    }
    /// A controller's LB and RB, or its hand past the page's edge: the Content Browser's page before or after, where
    /// there's an arrow for it.
    pub fn turn_page(&mut self,node:&mut Node,step:i32)->bool{
        if !self.extra.cb||self.extra.cb_page_of.is_some()||self.extra.cb_cat_of.is_some()||self.extra.chal_open.is_some(){return false;}
        let arrow=format!("{BASE}/ContentBrowser/Container/{}",if step<0{"Pagination/PreviousPageBtn"}else{"Pagination/NextPageBtn"});
        if !node.find(&arrow).is_some_and(|n|n.active&&n.alpha==1.0){return false;}
        self.extra.cb_page=(self.extra.cb_page as i64+step as i64).max(0) as usize;self.refresh_browser(node);true
    }
    fn click_browser(&mut self,node:&mut Node,pointer:Vec2)->bool{
        let hit=|n:&Node,path:&str|n.rect(path).is_some_and(|r|r.contains(pointer));
        // (A mod's page or a challenge's rules take every click: their click blockers cover the browser.)
        if self.extra.cb_ody&&self.extra.cb_cat_of.is_some(){self.click_catalog_page(node,pointer);return true;}
        if self.extra.cb_page_of.is_some(){self.click_mod_page(node,pointer);return true;}
        if self.extra.chal_open.is_some(){self.click_rules(node,pointer);return true;}
        let c=format!("{BASE}/ContentBrowser/Container");let vl=format!("{c}/CenterGroup/VerticalLayout");
        let was=self.extra.cb_focus;self.extra.cb_focus=false;
        if hit(node,&format!("{vl}/SearchBar/SearchPanel/SearchField")){self.extra.cb_focus=true;self.refresh_browser(node);return true;}
        for (tab,library) in [("ContentBrowserTab",false),("LibraryTab",true)]{
            if hit(node,&format!("{c}/TopTabs/{tab}")){self.extra.cb_library=library;self.extra.cb_page=0;self.refresh_browser(node);return true;}
        }
        // The filter tabs: Challenges (when its card was exported) and Mods.
        for (tab,chal,maps) in [("ChallengesTog",true,false),("MapsTog",true,true),("ModsTog",false,false)]{
            if hit(node,&format!("{vl}/FiltersBar/FiltersLayout/{tab}"))&&(!chal||self.extra.chal_card.is_some()){
                if self.extra.cb_chal!=chal||self.extra.cb_ody||self.extra.cb_maps!=maps{self.extra.cb_chal=chal;self.extra.cb_maps=maps;self.extra.cb_ody=false;self.notice=None;self.extra.cb_page=0;self.extra.cb_query.clear();}
                self.refresh_browser(node);return true;
            }
        }
        if hit(node,&format!("{vl}/FiltersBar/FiltersLayout/OdysseysTog")){
            if !self.extra.cb_ody{self.extra.cb_ody=true;self.notice=None;self.extra.cb_chal=false;self.extra.cb_maps=false;self.extra.cb_page=0;self.extra.cb_query.clear();}
            self.refresh_browser(node);return true;
        }
        if hit(node,&format!("{c}/FlavorDropdown")){
            let all=crate::community_mods::Sort::ALL;
            let i=all.iter().position(|(s,_,_)|*s==self.extra.listing_sort).unwrap_or(0);
            if self.extra.cb_chal{self.extra.chal_sort=(self.extra.chal_sort+1)%crate::community_index::SORTS.len();}
            else{self.extra.listing_sort=all[(i+1)%all.len()].0;self.sync_listing();}
            self.extra.cb_page=0;self.refresh_browser(node);return true;
        }
        for (btn,step) in [("PreviousPageBtn",-1i64),("NextPageBtn",1)]{
            if hit(node,&format!("{c}/Pagination/{btn}"))&&node.find(&format!("{c}/Pagination/{btn}")).is_some_and(|n|n.alpha==1.0){self.extra.cb_page=(self.extra.cb_page as i64+step).max(0) as usize;self.refresh_browser(node);return true;}
        }
        if hit(node,&format!("{c}/RefreshBtn")){
            self.notice=None;
            self.extra.previews.retry_errors();
            if self.extra.cb_ody{self.fetch_index();}
            else if self.extra.cb_chal{self.chal_index().refresh();if self.extra.cb_maps{self.extra.nk_maps.reset();}}else{self.extra.mods_index.refresh();self.sync_listing();}
            self.extra.cb_page=0;self.refresh_browser(node);return true;
        }
        // (Create on the Mods tab opens the Creator Hub: ContentBrowser.OnClickCreate.)
        let shown=|p:&str|node.find(&format!("{c}/ButtonsGroup")).is_some_and(|g|g.active&&g.find(p).is_some_and(|n|n.active));
        if shown("ContinueBtn")&&hit(node,&format!("{c}/ButtonsGroup/ContinueBtn")){self.extra.play=Some(None);return true;}
        if shown("CreateBtn")&&hit(node,&format!("{c}/ButtonsGroup/CreateBtn")){self.show_hub(node);return true;}
        let in_grid=node.in_view(&format!("{vl}/ScrollArea/Viewport"),pointer);
        if self.extra.cb_chal{
            // (A card's Play starts it; the rest of the card opens its rules: ChallengePanel.)
            for (k,m) in self.chal_list().iter().enumerate().skip(self.extra.cb_page*Self::CB_PAGE).take(Self::CB_PAGE){
                if !in_grid{break;}
                let card=format!("{vl}/ScrollArea/Viewport/GridLayoutGroup/Card{k}");
                if hit(node,&format!("{card}/Background/SecondaryActions/FavouriteToggle")){
                    let result=self.extra.favourites.toggle_item(&self.root,self.extra.cb_maps,m);
                    self.save_heart(node,result);
                    return true;
                }
                if hit(node, &format!("{card}/Background/SecondaryActions/LikeToggle")) { return true; }
                // (A map's card, anywhere, plays it: its details are the game's own map select.)
                if self.extra.cb_maps{
                    if hit(node,&card){self.play_map(&m.id);self.refresh_browser(node);return true;}
                    continue;
                }
                if hit(node,&format!("{card}/PlayButton")){if self.saved_challenge().as_deref()==Some(m.id.as_str()){self.extra.play=Some(None);}else{self.open_challenge(&m.id,true);}self.refresh_browser(node);return true;}
                if hit(node,&card){self.open_challenge(&m.id,false);self.refresh_browser(node);return true;}
            }
            if was{self.refresh_browser(node);}
            return false;
        }
        if self.extra.cb_ody{
            // (A RustTD6 mod's card opens its page: ModPanel.OnOpenClicked.)
            for (k,m) in self.catalog_list().iter().enumerate().skip(self.extra.cb_page*Self::CB_PAGE).take(Self::CB_PAGE){
                if in_grid&&hit(node,&format!("{vl}/ScrollArea/Viewport/GridLayoutGroup/Card{k}")){self.extra.cb_cat_of=Some(m.id.clone());self.notice=None;self.refresh_browser(node);return true;}
            }
            if was{self.refresh_browser(node);}
            return false;
        }
        let list=self.browser_list();
        for (k,m) in list.iter().enumerate().skip(self.extra.cb_page*Self::CB_PAGE).take(Self::CB_PAGE){
            if !in_grid{break;}
            let card=format!("{vl}/ScrollArea/Viewport/GridLayoutGroup/Card{k}");
            if hit(node,&format!("{card}/Background/SecondaryActions/FavouriteToggle")){
                let result=self.extra.favourites.toggle_mod(&self.root,m);
                self.save_heart(node,result);
                return true;
            }
            if hit(node, &format!("{card}/Background/SecondaryActions/LikeToggle")) { return true; }
            if hit(node,&card){
                // (The game's mod page over the browser: ModPanel.OnOpenClicked.)
                if self.extra.mod_page{self.extra.cb_page_of=Some(m.id.clone());self.refresh_browser(node);return true;}
                self.extra.cb=false;node.set_active(&format!("{BASE}/ContentBrowser"),false);
                self.extra.listing_pick=Some(m.id.clone());self.set_view(node,false);self.filter=ModFilter::Browse;self.reset_details=true;self.refresh_list(node);return true;
            }
        }
        if was{self.refresh_browser(node);}
        false
    }
    /// A share code opens its details. Other text searches the list.
    fn browser_text(&mut self,node:&mut Node,text:&str,erase:bool,enter:bool){
        if erase{self.extra.cb_query.pop();}
        for ch in text.chars().filter(|c|!c.is_control()){if self.extra.cb_query.chars().count()<128{self.extra.cb_query.push(ch);}}
        // (A share link opens its own kind's tab, wherever it is pasted: BrowserBase.TryReadShareLink.)
        let link=self.extra.cb_query.contains("join.btd6.com/");
        if enter&&link{
            let kind=["Challenge","Map","Mod"].into_iter().find(|k|crate::community_mods::parse_code_of(&self.extra.cb_query,k).is_ok());
            if let Some(k)=kind{self.extra.cb_ody=false;self.extra.cb_chal=k!="Mod"&&self.extra.chal_card.is_some();self.extra.cb_maps=k=="Map"&&self.extra.cb_chal;self.notice=None;}
        }
        if enter&&self.extra.cb_ody&&!link{self.extra.cb_focus=false;}
        else if enter&&self.extra.cb_chal{
            // (A challenge's code or join.btd6.com/Challenge link opens its rules; other text
            // searches the challenges loaded.)
            self.extra.cb_focus=false;
            let q=self.extra.cb_query.trim().to_owned();
            let listed=self.chal_list().iter().any(|m|m.name.eq_ignore_ascii_case(&q));
            if self.extra.cb_maps{
                if !listed{match crate::community_mods::parse_code_of(&q,"Map"){
                    Ok(code)=>{self.extra.cb_query.clear();self.notice=None;self.play_map(&code);}
                    Err(e) if q.contains("join.btd6.com/")=>{self.notice=Some(e);}
                    Err(_)=>{}
                }}
            }else if !listed{match crate::community_mods::parse_code_of(&q,"Challenge"){
                Ok(code)=>{self.extra.cb_query.clear();self.notice=None;self.open_challenge(&code,false);}
                Err(e) if q.contains("join.btd6.com/")=>{self.notice=Some(e);}
                Err(_)=>{}
            }}
        }else if enter{
            self.extra.cb_focus=false;
            let q=self.extra.cb_query.trim().to_owned();
            let listed=matches!(&self.extra.listing,Some(Ok(l)) if l.mods.iter().any(|m|m.name.eq_ignore_ascii_case(&q)));
            if !listed{
                match crate::community_mods::parse_code(&q){
                    Ok(code)=>{
                        if self.extra.mod_page {
                            self.extra.cb_page_of = Some(code);
                            self.extra.cb_query.clear();
                            self.notice = None;
                        } else {
                            let root = self.root.clone();
                            self.notice = Some(match self.extra.community.add(&root, code.clone()) {
                                Ok(()) => format!("Adding {code}..."),
                                Err(e) => e,
                            });
                        }
                    }
                    Err(e) if q.contains("join.btd6.com/")=>{self.notice=Some(e);}
                    Err(_)=>{}
                }
            }
        }
        self.extra.cb_page=0;self.refresh_browser(node);
    }
    /// Create Mod / Edit Mod was clicked: open the Mod Editor on this (None: a new mod).
    pub fn take_editor_request(&mut self)->Option<Option<PathBuf>>{self.extra.editor.take()}
    /// A community challenge's Play: the game to start (map, mode, rules) and its code; none within: the saved one goes on.
    pub fn take_play_request(&mut self)->Option<Option<(crate::community_index::Planned,String)>>{self.extra.play.take()}
    /// The challenge whose game is saved.
    fn saved_challenge(&self)->Option<String>{
        crate::saved_games::summary(&self.root,crate::saved_games::CHALLENGE_KEY).map(|s|s["community"].as_str().unwrap_or_default().to_owned())
    }
    fn text(&self,name:&str,value:&str,height:f32,title:bool)->Node{self.protos().text(name,value,height,title)}
    /// A paragraph of the details, `width` across (DW when 0) and as tall as its text needs at
    /// `size` (shrinking a little rather than overflowing if the estimate is short).
    fn para(&self,name:&str,value:&str,size:f32,width:f32)->Node{self.protos().para(name,value,size,width)}
    fn protos(&self)->RowProtos<'_>{RowProtos{title:&self.title,body:&self.body,button:&self.button}}
    pub fn dismiss(&mut self,node:&mut Node)->bool{
        if self.extra.hub{
            if self.extra.info.dismiss(){return true;}
            self.close_hub(node);return true;
        }
        if self.extra.cb_focus{self.extra.cb_focus=false;self.refresh_browser(node);return true;}
        // (Back on a mod's page returns to the browser.)
        if self.extra.cb&&self.extra.cb_page_of.take().is_some(){self.refresh_browser(node);return true;}
        if self.extra.cb&&self.extra.cb_cat_of.take().is_some(){self.notice=None;self.refresh_browser(node);return true;}
        if self.extra.cb&&self.extra.chal_open.take().is_some(){self.extra.chal_play=false;self.extra.chal_error=None;self.refresh_browser(node);return true;}
        if self.cancel_edit(node){return true;}
        false
    }
    fn rebuild(&mut self,node:&mut Node){
        self.load_rows();
        self.refresh_list(node);
    }
    /// The cards again (in the saved order), the selection kept by key.
    /// Its key and mouse claims that an enabled mod above it in the list already has (`mod_input`).
    fn input_problems(&self,card:&Card)->Vec<String>{
        let (Some(id),Some(_))=(&card.id,&card.input)else{return Vec::new()};
        if !self.selected.contains(id){return Vec::new();}
        let on=self.rows.iter().filter_map(|c|Some((c.id.as_deref()?,c.name.as_str(),c.input.as_ref()?))).filter(|c|self.selected.contains(c.0));
        crate::mod_input::conflicts(on).into_iter().filter(|c|c.0==*id).map(|c|c.1).collect()
    }
    fn load_rows(&mut self){
        let key=self.focus.and_then(|i|self.rows.get(i)).map(|r|r.key.clone());
        self.extra.downloads = crate::community_mods::list(&self.root);
        self.rows=cards(&self.root,&self.catalog,&self.extra.downloads,&self.selected,&self.overrides);
        apply_order(&mut self.rows,&self.extra.order);
        self.focus=key.and_then(|k|self.rows.iter().position(|r|r.key==k)).or_else(||(!self.rows.is_empty()).then_some(0));
    }
    /// The section's rows (indices into `rows`) that the search matches, in list order.
    /// Where the import of BTD6 mods stands, when there is something to say: the text, whether
    /// it's a problem, whether it's running (a spinner).
    fn import_status(&self)->Option<(String,bool,bool)>{
        let waiting:Vec<&str>=self.rows.iter().filter(|c|c.pending).map(|c|c.name.as_str()).collect();
        let names=|v:&[&str]|{let mut s=v.iter().take(3).copied().collect::<Vec<_>>().join(", ");if v.len()>3{s=crate::lang::ours_fmt("{0} and {1} more",&[&s,&(v.len()-3)]);}s};
        if crate::official_mods::running(){
            let (stage,secs)=crate::official_mods::progress();
            let mut s=format!("Importing BTD6 mods... {secs} s");
            if !stage.is_empty(){s.push_str(&format!(" \u{2022} {stage}"));}
            if !waiting.is_empty(){s.push_str(&format!("\nWaiting: {}",names(&waiting)));}
            return Some((s,false,true));
        }
        if let Some(e)=crate::official_mods::last_error(){
            return Some((format!("The last import of BTD6 mods failed: {e}\nPress Reload Mods to try again."),true,false));
        }
        if waiting.is_empty(){return None;}
        if !self.root.join("game_model/sim_guids.bytes").is_file(){
            return Some(("BTD6 mods can't be imported: this install's game data is older than BTD6 58.0. Run setup again.".into(),true,false));
        }
        Some((format!("Not imported yet: {}. Press Reload Mods to import.",names(&waiting)),false,false))
    }
    /// The import's status strip at the top of the Mod Manager list (a spinner while it runs).
    fn status_row(&self,text:&str,bad:bool,spinning:bool)->Node{
        let h=text_height(text,ROW_W-200.0,44.0).max(130.0);
        let mut row=panel("ImportStatus",vec2(ROW_W,h),if bad{Color::new(0.45,0.16,0.08,0.9)}else{MM_SUBHEADER});
        if let Some(img)=&mut row.img{img.sprite=Some("SmallSquareWhite".into());}
        row.le_pref=row.rt.size;
        if spinning{
            let mut wheel=panel("Spinner",vec2(90.0,90.0),Color::new(0.6887,0.6887,0.6887,1.0));
            if let Some(img)=&mut wheel.img{img.sprite=Some("LoadingWheel".into());img.kind=0;img.preserve=true;}
            wheel.spin_rate= -270.0;
            place(&mut wheel,vec2(0.0,0.5),vec2(0.5,0.5),vec2(80.0,0.0),vec2(90.0,90.0));row.children.push(wheel);
        }
        let mut t=self.para("Text",text,44.0,ROW_W-200.0);
        place(&mut t,vec2(0.0,0.5),vec2(0.0,0.5),vec2(if spinning{150.0}else{40.0},0.0),vec2(ROW_W-200.0,h-10.0));
        if let Some(x)=&mut t.txt{x.color=if bad{BAD}else{WHITE};x.v=512;}
        row.children.push(t);row
    }
    fn refresh_list(&mut self,node:&mut Node){
        if self.extra.cb{self.refresh_browser(node);return;}
        self.refresh_popup(node);
        // (A mod's details over the Mod Manager follow its changes.)
        if self.extra.mm_details{self.details(node);}
    }
    /// The details' header: the icon, the name (in the page's accent) and a version / author line,
    /// with `button` (Reset to Defaults, Install) at the line's right end.
    fn detail_header(&self,icon:&str,name:&str,accent:Color,line:&str,button:Option<Node>)->Node{
        let mut header=block();header.name="Header".into();header.rt.size=vec2(DW,300.0);header.le_pref=vec2(DW,300.0);
        if let Some(mut n)=self.template.find("TrackIcon").cloned(){
            n.name="Icon".into();
            if let Some(img)=&mut n.img{img.sprite=Some(icon.into());img.preserve=true;}
            place(&mut n,vec2(0.0,1.0),vec2(0.5,0.5),vec2(140.0,-150.0),vec2(230.0,230.0));header.children.push(n);
        }
        let mut title=self.text("Name",name,150.0,true);
        place(&mut title,vec2(0.0,1.0),vec2(0.0,0.5),vec2(300.0,-90.0),vec2(DW-320.0,150.0));
        if let Some(t)=&mut title.txt{t.auto=true;t.min=42.0;t.max=80.0;t.wrap=true;t.color=accent;}
        header.children.push(title);
        let mut sub=self.text("Version",line,90.0,false);
        place(&mut sub,vec2(0.0,1.0),vec2(0.0,0.5),vec2(300.0,-235.0),vec2(DW-320.0-if button.is_some(){620.0}else{0.0},90.0));
        if let Some(t)=&mut sub.txt{t.size=50.0;t.max=50.0;t.min=32.0;t.auto=true;t.wrap=false;}
        header.children.push(sub);
        if let Some(mut b)=button{
            place(&mut b,vec2(0.0,1.0),vec2(0.5,0.5),vec2(DW-290.0,-235.0),vec2(560.0,120.0));
            if let Some(t)=b.find_mut("Text").and_then(|n|n.txt.as_mut()){t.size=52.0;t.min=36.0;t.max=52.0;}
            header.children.push(b);
        }
        header
    }
    fn details(&self,node:&mut Node){
        let mut children=Vec::new();
        if let Some(card)=self.focus.and_then(|i|self.rows.get(i)){
            if !card.gallery.is_empty(){
                let sprites:Vec<Option<String>>=(0..card.gallery.len()).map(|g|Some(format!("mod-browser/{}/g{g}",card.key))).collect();
                children.push(self.gallery_block(&sprites));
            }
            let can_reset=card.error.is_none()&&(!card.settings.is_empty()||card.id.as_ref().is_some_and(|id|self.overrides.contains_key(id)));
            let mut version=if card.version.is_empty(){if card.btd6{crate::lang::ours("BTD6 mod")}else{crate::lang::ours("Local mod")}}else{format!("{} {}",crate::lang::ours("Version"),card.version)};
            if let Some(code)=&card.community{version.push_str(&format!(" \u{2022} {}",crate::lang::ours_fmt("Code {0}",&[code])));}
            // ("BTD6 Mod Editor" is what every import carries, not who made it.)
            if !card.author.is_empty()&& !card.btd6{version.push_str(&format!(" \u{2022} {} {}",crate::lang::ours("by"),card.author));}
            let reset=can_reset.then(||self.control_button("ResetSettings","Reset to Defaults",vec2(560.0,120.0)))
                .or_else(||(card.created.is_some()).then(||self.control_button("EditMod","Edit Mod",vec2(560.0,120.0))))
                .or_else(||(card.community.is_some()).then(||self.control_button("RemoveCommunity","Remove",vec2(560.0,120.0))));
            let icon=if card.studio.is_some(){self.icon_sprite(card.studio.as_ref())}else{card_sprite(card)};
            children.push(self.detail_header(&icon,&card.name,accent(card.accent.as_deref()),&version,reset));
            // (Pending and greyed BTD6 mods: where the import stands, in plain words.)
            if card.pending{
                let state=if crate::official_mods::running(){"Importing it now; it can be switched on when that's done."}
                    else if !self.root.join("game_model/sim_guids.bytes").is_file(){"BTD6 mods can't be imported: this install's game data is older than BTD6 58.0. Run setup again."}
                    else{"Not imported yet. Press Reload Mods to import it."};
                children.push(self.text("ImportTitle","IN RUSTTD6",110.0,true));
                children.push(self.para("ImportState",state,50.0,0.0));
            }
            if card.error.is_some(){children.push(self.text("ImportTitle",if card.btd6{"WHY IT CAN'T BE APPLIED"}else{"NEEDS ATTENTION"},110.0,true));}
            let description=card.error.as_deref().unwrap_or(&card.description);
            if !description.is_empty(){
                let mut desc=self.para(if card.error.is_some(){"ImportState"}else{"Description"},description,52.0,0.0);
                if card.error.is_some()&& let Some(t)=&mut desc.txt{t.color=BAD;}
                children.push(desc);
            }
            if card.error.is_some()&&!card.description.is_empty(){children.push(self.para("Description",&card.description,48.0,0.0));}
            // (Mod input: a key or button an earlier mod in the list claims; not an error, the
            // earlier one has it.)
            let input_problems=self.input_problems(card);
            if !input_problems.is_empty(){
                children.push(self.text("InputTitle","INPUT CONFLICT",110.0,true));
                let mut p=self.para("InputProblems",&input_problems.join("\n"),48.0,0.0);
                if let Some(t)=&mut p.txt{t.color=YELLOW;}children.push(p);
            }
            // (Mod shaders: each target that fell back to stock at the last match load, mod_shaders.)
            let shader_problems=card.shader_problems();
            if !shader_problems.is_empty(){
                children.push(self.text("ShaderTitle","SHADER PROBLEM",110.0,true));
                let mut p=self.para("ShaderProblems",&shader_problems.join("\n"),48.0,0.0);
                if let Some(t)=&mut p.txt{t.color=BAD;}children.push(p);
            }
            // (Mod shaders: on with the mod unless the player turns them off here, the one control;
            // also switched off after a stall or a hang. Each player's own choice, in co-op too.)
            if let (Some(about),Some(id),None)=(&card.shaders,&card.id,&card.error){
                let settings=crate::read_settings(&self.root);
                children.push(self.text("ShadersTitle","SHADERS",110.0,true));
                let mut what="This mod changes how the game world is drawn (never the menus or the HUD).".to_owned();
                if !about.is_empty(){what.push_str(&format!("\n{about}"));}
                children.push(self.para("ShaderAbout",&what,48.0,0.0));
                children.push(self.switch_row("shader_use","Use its shaders","Only for you: other players choose for themselves. Off: the game's own look.",crate::shader_guard::mod_on(&settings,id)));
            }
            if let Some(code)=card.community.as_ref().filter(|_|card.error.is_none()&&!card.pending){
                children.push(self.para("About",&format!("From BTD6's Content Browser (code {code}): downloaded once from Ninja Kiwi's public content server, kept on this PC and imported like a mod made with BTD6's Mod Editor. Remove deletes the download and its import."),42.0,0.0));
            }
            if card.error.is_none()&&!card.pending{
                let mut effects=Vec::new();
                if let Some(cash)=card.rules.starting_cash.filter(|_|card.settings.starting_cash.is_none()){effects.push(format!("Starting cash: ${}",super::account_preview::number(cash)));}
                if let Some(lives)=card.rules.starting_lives.filter(|_|card.settings.starting_lives.is_none()){effects.push(format!("Starting lives: {}",super::account_preview::number(lives)));}
                if effects.is_empty()&&card.rules==SandboxRules::default()&&card.changes==0{effects.push("No gameplay changes in this mod.".into());}
                if !effects.is_empty(){
                    children.push(self.text("EffectsTitle","WHAT IT CHANGES",110.0,true));
                    children.push(self.para("Effects",&effects.join("\n"),52.0,0.0));
                }
                // Starting cash and lives, then the mod's own settings (its content's `$setting`s).
                let controls=card.settings.controls();
                if !controls.is_empty()||card.id.as_ref().is_some_and(|id|self.overrides.contains_key(id)) {
                    children.push(self.text("SettingsTitle","SETTINGS",110.0,true));
                    children.push(self.para("SettingsScope",&crate::lang::ours("These apply to all matches. A Custom match's rules can set their own."),46.0,0.0));
                    if let Some(error)=self.catalog.entries.iter().filter_map(|e|e.manifest.as_ref().ok())
                        .find(|m|Some(&m.id)==card.id.as_ref()).and_then(|m|m.resolved(&self.overrides).err()) {
                        let mut warning=self.para("SettingsError",&error,52.0,0.0);
                        if let Some(t)=&mut warning.txt{t.color=BAD;}children.push(warning);
                    }
                    children.extend(self.protos().setting_rows(&controls,&|k|card.rules.get(k),accent(card.accent.as_deref())));
                }
            }
            // (Installed from RustTD6's catalogue: Remove takes that copy away; the Content Browser's
            // RustTD6 Mods tab adds it again.)
            if card.id.as_ref().is_some_and(|id|crate::mod_catalog::from_catalog(&modding::directory(&self.root)).iter().any(|(c,_)|c==id)){
                let mut remove=self.control_button("RemoveButton","Remove",vec2(560.0,120.0));
                if let Some(img)=&mut remove.img{img.sprite=Some("RedBtnLong".into());}
                children.push(remove);
            }
        }else{children.push(self.para("EmptyDetails","Select a mod to see its description and effects.",55.0,0.0));}
        if let Some(content)=node.find_mut(DETAILS){replace_children(content,children);}
    }
    /// A switch's row (a mod's shaders): a dark strip with its name over what it does, and the
    /// switch (`Toggle`) at the right end.
    fn switch_row(&self,key:&str,label:&str,what:&str,on:bool)->Node{
        let (text_x,right)=(190.0,380.0);
        let text_w=DW-text_x-right;
        let what_h=text_height(what,text_w,42.0);
        let height=(15.0+72.0+what_h+15.0).max(180.0);
        let mut row=block();row.name=format!("sw_{key}");row.rt.size=vec2(DW,height);row.le_pref=row.rt.size;
        let mut strip=panel("Strip",Vec2::ZERO,Color::new(0.0,0.0,0.0,0.16));
        strip.rt.amin=Vec2::ZERO;strip.rt.amax=Vec2::ONE;strip.rt.size=Vec2::ZERO;row.children.push(strip);
        let mut name=self.text("Value",label,72.0,false);
        place(&mut name,vec2(0.0,1.0),vec2(0.0,1.0),vec2(text_x,-15.0),vec2(text_w,72.0));
        if let Some(t)=&mut name.txt{t.size=56.0;t.max=56.0;t.min=40.0;t.auto=true;t.wrap=false;t.color=WHITE;}
        row.children.push(name);
        let mut about=self.para("About",what,42.0,text_w);
        place(&mut about,vec2(0.0,1.0),vec2(0.0,1.0),vec2(text_x,-87.0),vec2(text_w,what_h));
        if let Some(t)=&mut about.txt{t.color=Color::from_rgba(212,230,250,255);}
        row.children.push(about);
        let mut toggle=native_switch(on);toggle.button=true;
        place(&mut toggle,vec2(1.0,0.5),vec2(1.0,0.5),vec2(-40.0,0.0),vec2(300.0,165.0));
        row.children.push(toggle);
        row
    }
    fn control_button(&self,name:&str,text:&str,size:Vec2)->Node{self.protos().button(name,text,size)}
    fn footer(&self,node:&mut Node){
        let issue=self.notice.clone().or_else(||self.catalog.compile_with(&self.selected,&self.overrides).err());
        // (Left of where Create Match's Continue sits, at the strip's right end.)
        let mut status=self.text("Status",issue.as_deref().unwrap_or(""),110.0,false);
        place(&mut status,vec2(0.0,0.5),vec2(0.0,0.5),vec2(60.0,0.0),vec2(PANEL.x-100.0-60.0-700.0,110.0));
        if let Some(t)=&mut status.txt{t.size=44.0;t.max=44.0;t.min=28.0;t.auto=true;t.color=BAD;}
        let mut action=block();action.name="Action".into();action.active=false;
        // (The popup says it on its sub-header strip instead, its own line otherwise.)
        if self.extra.popup{
            let sub=format!("{BASE}/ModManager/Panel/SubHeader/SubHeaderTxt");
            node.set_text(&sub,issue.as_deref().unwrap_or("Mods at the top of the list will be applied first"));
            if let Some(t)=node.find_mut(&sub).and_then(|n|n.txt.as_mut()){t.color=if issue.is_some(){BAD}else{WHITE};}
        }
        if let Some(footer)=node.find_mut(FOOTER){footer.active=issue.is_some()&&!self.extra.popup;footer.children=vec![status,action];}
    }
    pub fn warm_icons(&mut self,sprites:&mut crate::ui::Sprites){
        for (name,path) in self.extra.art_new.drain(..){sprites.register_file(&name,&path,MODS_BUTTON_SPRITE);self.extra.art_ready.insert(name);self.extra.icons_repaint=true;}
        for (key,path) in self.extra.icons_new.drain(..){sprites.register_file(&crate::mod_icon::sprite_name(&key),&path,MODS_BUTTON_SPRITE);self.extra.icons_ready.insert(key);self.extra.icons_repaint=true;}
        if !sprites.has(CODE_SPRITE){
            let icon=self.root.join("sprites/MainMenuUiAtlas/EnterCodeIcon.png");
            if icon.is_file(){sprites.register_file(CODE_SPRITE,&icon,"ShareAndroidIcon");}
        }
        if !std::mem::take(&mut self.icons_dirty){return;}
        for card in &self.rows{
            if let Some(path)=&card.icon{sprites.register_file(&card_sprite(card),path,MODS_BUTTON_SPRITE);}
            for (g,path) in card.gallery.iter().enumerate(){sprites.register_file(&format!("mod-browser/{}/g{g}",card.key),path,MODS_BUTTON_SPRITE);}
        }
    }
    fn begin_edit(&mut self,node:&mut Node,key:&str){
        self.search_focus=false;
        let Some(card)=self.focus.and_then(|i|self.rows.get(i)) else{return;};
        let Some(id)=card.id.clone() else{return;};
        let Some(value)=card.rules.get(key) else{return;};
        self.edit=Some(NumberEdit{id,key:key.into(),text:format!("{value:.0}"),select_all:true});
        self.notice=None;self.paint_edit(node);self.footer(node);
    }
    fn paint_edit(&self,node:&mut Node){
        if let Some(edit)=&self.edit{
            let field=format!("{DETAILS}/{}/Input",edit.key);
            node.set_img_color(&field,Color::from_rgba(255,213,56,255));
            let path=format!("{field}/Text");
            node.set_text(&path,&format!("{} |",edit.text));
            if let Some(t)=node.find_mut(&path).and_then(|n|n.txt.as_mut()){t.color=YELLOW;}
        }
    }
    fn edit_text(&mut self,node:&mut Node,text:&str,erase:bool,select_all:bool){
        let Some(edit)=&mut self.edit else{return;};
        if select_all{edit.select_all=true;}
        if erase{if edit.select_all{edit.text.clear();}else{edit.text.pop();}edit.select_all=false;}
        for c in text.chars().filter(char::is_ascii_digit){
            if edit.select_all{edit.text.clear();edit.select_all=false;}
            if edit.text.len()<20{edit.text.push(c);}
        }
        self.paint_edit(node);
    }
    pub fn cancel_edit(&mut self,node:&mut Node)->bool{
        if self.edit.take().is_none(){return false;}
        self.notice=None;self.details(node);self.footer(node);true
    }
    fn commit_edit(&mut self,node:&mut Node)->bool{
        let Some(edit)=&self.edit else{return true;};
        let Some(card)=self.focus.and_then(|i|self.rows.get(i)).filter(|c|c.id.as_deref()==Some(edit.id.as_str())) else{return self.cancel_edit(node);};
        let Some(control)=card.settings.control(&edit.key) else{return self.cancel_edit(node);};
        let value=edit.text.parse::<f64>().ok().filter(|v|control.accepts(*v));
        let Some(value)=value else{
            self.notice=Some(format!("Enter a whole number from {} to {}, in steps of {}. Press Esc to cancel.",control.min,control.max,control.step));
            self.footer(node);return false;
        };
        let mut rules=card.rules.clone();rules.set(&edit.key,value);
        self.overrides.insert(edit.id.clone(),rules.saved(&card.settings));self.edit=None;
        self.pending_settings=Some(self.overrides.clone());self.notice=None;self.rebuild(node);true
    }
    pub fn input(&mut self,node:&mut Node){
        let (w,h)=(screen_width(),screen_height());
        self.fit(node,vec2(w,h)/crate::render3d::canvas_scale(w,h));
        self.poll_catalog(node);
        if self.extra.hub&&let Some(hub)=node.find_mut(&format!("{BASE}/{HUB}"))&&self.extra.info.frame(hub){self.extra.editor=Some(None);self.extra.hub_editing=true;}
        self.poll_community(node);
        if self.extra.cb&&self.extra.cb_focus{
            let ctrl=crate::text_input::command_down();
            let mut text=String::new();while let Some(c)=get_char_pressed(){if !ctrl{text.push(c);}}
            if ctrl&&is_key_pressed(KeyCode::V){text=macroquad::miniquad::window::clipboard_get().unwrap_or_default();}
            let erase=crate::text_input::backspace_repeat()||is_key_pressed(KeyCode::Delete);
            let enter=is_key_pressed(KeyCode::Enter)||is_key_pressed(KeyCode::KpEnter);
            if !text.is_empty()||erase||enter{self.browser_text(node,&text,erase,enter);}
            return;
        }
        if self.edit.is_none(){return;}
        let ctrl=crate::text_input::command_down();
        let mut typed=String::new();while let Some(c)=get_char_pressed(){if !ctrl{typed.push(c);}}
        if ctrl&&is_key_pressed(KeyCode::V){
            let pasted=macroquad::miniquad::window::clipboard_get().unwrap_or_default();
            if pasted.chars().any(|c|!c.is_ascii_digit()&&!c.is_whitespace()&&c!=','){
                self.notice=Some("Paste a whole number, without decimals or other text.".into());self.footer(node);return;
            }
            typed=pasted;
        }
        let erase=crate::text_input::backspace_repeat()||is_key_pressed(KeyCode::Delete);
        if !typed.is_empty()||erase||(ctrl&&is_key_pressed(KeyCode::A)){self.edit_text(node,&typed,erase,ctrl&&is_key_pressed(KeyCode::A));}
        if is_key_pressed(KeyCode::Enter)||is_key_pressed(KeyCode::KpEnter){self.commit_edit(node);}
    }
    fn toggle(&mut self,node:&mut Node,index:usize){
                let Some(card)=self.rows.get(index) else{return;};
        let Some(id)=card.id.clone() else{return;};
        if card.error.is_some()&&!self.selected.contains(&id){return;}
        if !self.selected.remove(&id){self.selected.insert(id);}
        let mut ids:Vec<_>=self.selected.iter().cloned().collect();ids.sort();
        self.pending=Some(ids);self.notice=None;self.rebuild(node);
    }
    pub fn click(&mut self,node:&mut Node,pointer:Vec2)->bool{
        if self.extra.hub{return self.click_hub(node,pointer);}
        if self.extra.cb{return self.click_browser(node,pointer);}
        if self.extra.popup{return if self.extra.mm_details{self.click_mm_details(node,pointer)}else{self.click_popup(node,pointer)};}
        false
    }

    /// The gallery: the image shown (a sprite, or None while it downloads), BTD6's carousel
    /// arrows either side and its page pips under it.
    fn gallery_block(&self,sprites:&[Option<String>])->Node{
        const FRAME_H:f32=860.0;const PIPS_H:f32=100.0;
        let at=self.extra.gallery_at.min(sprites.len().saturating_sub(1));
        let mut g=block();g.name="Gallery".into();g.rt.size=vec2(DW,FRAME_H+PIPS_H);g.le_pref=g.rt.size;
        let mut frame=panel("Frame",vec2(DW,FRAME_H),Color::from_rgba(42,76,120,255));
        place(&mut frame,vec2(0.5,1.0),vec2(0.5,1.0),Vec2::ZERO,vec2(DW,FRAME_H));frame.clip=true;
        match &sprites[at]{
            Some(sprite)=>{
                let mut shot=panel("Shot",vec2(DW-40.0,FRAME_H-40.0),WHITE);
                if let Some(img)=&mut shot.img{img.sprite=Some(sprite.clone());img.kind=0;img.preserve=true;}
                place(&mut shot,vec2(0.5,0.5),vec2(0.5,0.5),Vec2::ZERO,vec2(DW-40.0,FRAME_H-40.0));frame.children.push(shot);
            }
            None=>{
                let mut wait=self.text("Loading","Loading image...",120.0,false);
                place(&mut wait,vec2(0.5,0.5),vec2(0.5,0.5),Vec2::ZERO,vec2(1200.0,120.0));
                if let Some(t)=&mut wait.txt{t.h=2;}frame.children.push(wait);
            }
        }
        g.children.push(frame);
        if sprites.len()>1{
            for (next,name,x) in [(false,"GalleryPrev",110.0),(true,"GalleryNext",DW-110.0)]{
                g.children.push(self.carousel.arrow(next,name,vec2(0.0,1.0),vec2(x,-FRAME_H*0.5),140.0,vec2(200.0,420.0)));
            }
            let mut pips=self.carousel.pips("GalleryPips",sprites.len(),at);
            place(&mut pips,vec2(0.5,0.0),vec2(0.5,0.0),vec2(0.0,18.0),vec2(DW*0.8,64.0));
            g.children.push(pips);
        }
        g
    }
    /// Prev / next or a pip on the gallery of `n` images; true when one was pressed.
    fn gallery_click(&mut self,node:&mut Node,pointer:Vec2,n:usize)->bool{
        let hit=|path:&str|node.rect(path).is_some_and(|r|r.contains(pointer));
        let at=self.extra.gallery_at%n.max(1);
        let to=if hit(&format!("{DETAILS}/Gallery/GalleryPrev")){(at+n-1)%n}else if hit(&format!("{DETAILS}/Gallery/GalleryNext")){(at+1)%n}
            else if let Some(i)=(0..n).find(|i|hit(&format!("{DETAILS}/Gallery/GalleryPips/Pip{i}"))){i}else{return false};
        self.extra.gallery_at=to;
        self.details(node);
        true
    }

    fn worker(&mut self)->&crate::mod_catalog::Worker{
        let root=self.root.clone();
        self.extra.worker.get_or_insert_with(||crate::mod_catalog::Worker::new(&root))
    }
    fn fetch_index(&mut self){self.extra.fetching=true;self.extra.index=None;self.worker().fetch_index();}
    /// A catalogue image as a sprite name, asked for once (None until it's in the cache).
    fn catalog_art(&mut self,sprite:String,art:&crate::mod_catalog::Art)->Option<String>{
        if self.extra.art_ready.contains(&sprite){return Some(sprite);}
        if self.extra.art_asked.insert(sprite.clone()){let a=art.clone();self.worker().art(sprite,a);}
        None
    }
    fn poll_catalog(&mut self,node:&mut Node){
        let Some(worker)=&self.extra.worker else{return};
        let done=worker.poll();
        if done.is_empty(){return;}
        for d in done{
            match d{
                crate::mod_catalog::Done::Index(r)=>{
                    if let Ok(i)=&r{crate::mod_updates::note_catalog(&self.root,i);}
                    self.extra.fetching=false;self.extra.index=Some(r);self.extra.online_focus=0;}
                crate::mod_catalog::Done::Art(sprite,Ok(path))=>self.extra.art_new.push((sprite,path)),
                crate::mod_catalog::Done::Art(_,Err(_))=>{}
                crate::mod_catalog::Done::Installed(id,r)=>{
                    self.extra.installing=None;
                    self.catalog=Catalog::scan(&modding::directory(&self.root));self.icons_dirty=true;
                    let update=self.extra.updating.take().is_some_and(|u|u==id);
                    if r.is_ok(){crate::mod_updates::took_catalog(&self.root,&id);if update{self.extra.updated_at=Some(std::time::Instant::now());}}
                    self.notice=Some(match r{
                        Ok(_) if update=>"Successfully updated!".to_owned(),
                        Ok(v)=>format!("Installed {id} {v}. Switch it on in the list."),
                        Err(_) if update=>"Could not get this version. Try again later.".to_owned(),
                        Err(e)=>format!("Couldn't install {id}: {e}")});
                    if update{self.load_rows();self.refresh_popup(node);}
                    // (An enabled mod that changed is reloaded, as Reload Mods does.)
                    let mut ids:Vec<_>=self.selected.iter().cloned().collect();ids.sort();self.pending=Some(ids);
                }
            }
        }
        // (Art that just arrived is registered by warm_icons first: paint on the next frame.)
        if self.extra.cb&&self.extra.cb_ody{self.refresh_browser(node);}
        else if self.filter==ModFilter::RustTD6{self.refresh_list(node);}
    }

    // ---- The Community tab: BTD6 community mods added by code (community_mods.rs) ----
    fn poll_community(&mut self,node:&mut Node){
        let mut changed=false;
        // The chunked lists: a finished request, then the next chunk the page shown needs
        // (community_index::Loader; one request at a time).
        if self.extra.mods_index.poll(){self.sync_listing();changed=true;}
        if self.extra.chal_index.as_mut().is_some_and(|i|i.poll()){changed=true;}
        if self.extra.maps_index.as_mut().is_some_and(|i|i.poll()){changed=true;}
        if self.extra.nk_maps.poll(){changed=true;}
        if self.extra.cb&&self.extra.cb_maps&&self.maps_fallback(){
            let sort=crate::community_index::SORTS[self.extra.chal_sort].0;
            self.extra.nk_maps.ensure(sort,(self.extra.cb_page+2)*Self::CB_PAGE);
        }
        if let Some((code,rx))=&self.extra.map_job
            && let Ok(r)=rx.try_recv(){
                let code=code.clone();self.extra.map_job=None;changed=true;
                match r{Ok(_)=>self.extra.map_choice=Some(code),Err(e)=>self.notice=Some(e)}
            }
        if self.extra.cb&&self.extra.cb_chal{
            if !self.extra.cb_library{
                let sort=crate::community_index::SORTS[self.extra.chal_sort].0;
                let loaded=self.chal_index().pager.rows(sort).len();
                let want=self.rows_wanted(loaded,self.chal_list().len());
                self.chal_index().ensure(sort,want);
            }
        }else if self.extra.cb&&!self.extra.cb_library{
            let sort=self.extra.listing_sort.key();
            let want=self.rows_wanted(self.extra.mods_index.pager.rows(sort).len(),self.browser_list().len());
            self.extra.mods_index.ensure(sort,want);
        }else if !self.extra.cb&&self.filter==ModFilter::Browse{
            self.extra.mods_index.ensure(self.extra.listing_sort.key(),self.extra.listing_limit.max(LISTING_PAGE)+LISTING_PAGE);
        }
        let root=self.root.clone();
        if let Some((code,r))=self.extra.chal_fetch.poll(&root){self.got_challenge(&code,r);changed=true;}
        if self.extra.cb&&self.extra.cb_chal{
            let cards: Vec<_> = if let Some(code) = &self.extra.chal_open {
                vec![crate::community_index::Item { id: code.clone(), ..Default::default() }]
            } else {
                self.chal_list().into_iter().skip(self.extra.cb_page * Self::CB_PAGE).take(Self::CB_PAGE).collect()
            };
            let blocked=self.extra.chal_fetch.pending().is_some();
            if self.extra.card_fetch.drive(&root,&cards,blocked,self.extra.cb_maps){changed=true;}
        }
        // Composed icons arrive next frame as sprites (warm_icons), then the rows repaint.
        let ready=self.extra.painter.take_ready();
        if !ready.is_empty(){self.extra.icons_new.extend(ready);}
        if std::mem::take(&mut self.extra.icons_repaint){changed=true;}
        // (The import's status and elapsed time, once a second while it runs, and once after.)
        if self.filter==ModFilter::Manager{
            let running=crate::official_mods::running();
            if (running||self.extra.status_tick.is_some())&&self.extra.status_tick.is_none_or(|t|t.elapsed()>=std::time::Duration::from_secs(1)){
                self.extra.status_tick=running.then(std::time::Instant::now);changed=true;
            }
        }
        else if self.extra.chal_fetch.pending().is_some()&&crate::official_mods::running()&&self.extra.status_tick.is_none_or(|t|t.elapsed()>=std::time::Duration::from_secs(1)){
            self.extra.status_tick=Some(std::time::Instant::now());changed=true;
        }
        if self.extra.cb&&!self.extra.cb_chal{
            // (The Content Browser's page of cards: their packages and icons, a few times a second.)
            let now=crate::community_mods::now();
            if self.extra.previews.poll(now){self.extra.preview_tick=None;changed=true;}
            if self.extra.preview_tick.is_none_or(|t|t.elapsed()>=std::time::Duration::from_millis(250))&&self.extra.previews.in_flight.len()<crate::community_mods::MAX_IN_FLIGHT{
                self.extra.preview_tick=Some(std::time::Instant::now());
                let mut wanted:Vec<String>=self.extra.cb_page_of.iter().cloned().collect();
                wanted.extend(self.browser_list().into_iter().skip(self.extra.cb_page*Self::CB_PAGE).take(Self::CB_PAGE).map(|m|m.id).filter(|id|self.extra.cb_page_of.as_ref()!=Some(id)));
                if !wanted.is_empty(){let root=self.root.clone();self.extra.previews.schedule(&root,&wanted,now);}
            }
        }else if self.filter==ModFilter::Browse{
            let now=crate::community_mods::now();
            if self.extra.previews.poll(now){self.extra.preview_tick=None;changed=true;}
            // (What is on screen is checked a few times a second, not every frame.)
            if self.extra.preview_tick.is_none_or(|t|t.elapsed()>=std::time::Duration::from_millis(250))&&self.extra.previews.in_flight.len()<crate::community_mods::MAX_IN_FLIGHT{
                self.extra.preview_tick=Some(std::time::Instant::now());
                let wanted=self.visible_listed(node);
                if !wanted.is_empty(){let root=self.root.clone();self.extra.previews.schedule(&root,&wanted,now);}
            }
        }
        if let Some((code,r))=self.extra.community.poll(){
            use crate::community_mods::{import_state,Import,Outcome};
            // (TakeVersionAsync: the new version is here, so the old one's copy goes; the import
            // then rewrites the mod from the new one, its on / off choice and place kept.)
            let took=self.extra.taking.take().filter(|_|r.is_ok());
            if let Some(old)=&took{
                if let Err(e)=crate::community_mods::retire(&self.root,old){self.notice=Some(e);}
                self.extra.downloads=crate::community_mods::list(&self.root);
                self.extra.updated_at=Some(std::time::Instant::now());
            }
            // (Added: its page shows where it stands; the Mod Manager lists it.)
            if r.is_ok(){self.extra.listing_pick=Some(code.clone());self.catalog=Catalog::scan(&modding::directory(&self.root));self.load_rows();}
            let should_import=matches!(r,Ok(Outcome::Downloaded))||(r.is_ok()&&import_state(&self.root,&code)==Import::Pending);
            let name=self.extra.downloads.iter().find(|m|m.code==code).map_or(&code, |m| &m.name);
            let failed_take=r.is_err()&&self.extra.cb_page_of.as_deref()==Some(code.as_str())&&crate::mod_updates::relation(&self.root,&self.extra.downloads,&code,self.extra.previews.get(&self.root,&code).as_ref())!=crate::mod_updates::Relation::None;
            self.notice=Some(match r{
                _ if took.is_some()=>"Successfully updated!".to_owned(),
                Err(_) if failed_take=>"Could not get this version. Try again later.".to_owned(),
                Ok(Outcome::Downloaded)=>{self.extra.code.clear();format!("Added {name} ({code}). Importing it; it shows in Mod Manager.")}
                Ok(Outcome::Unchanged)=>{self.extra.code.clear();format!("{name} ({code}) is up to date.")}
                Ok(Outcome::Recent(_))=>{self.extra.code.clear();format!("{name} ({code}) was checked less than 20 minutes ago; using the downloaded copy.")}
                Err(e)=>e,
            });
            // (The import skips packages it already converted, so a re-run is quick.)
            if should_import||took.is_some(){crate::official_mods::refresh_in_background(&self.root);}
            changed=true;
        }
        // (Newer versions found in the background, and "Successfully updated!" timing out.)
        let g=crate::mod_updates::generation();
        if g!=self.extra.updates_seen{
            self.extra.updates_seen=g;changed=true;
            // (Auto-update may have replaced mods meanwhile.)
            self.catalog=Catalog::scan(&modding::directory(&self.root));self.extra.downloads=crate::community_mods::list(&self.root);self.icons_dirty=true;self.load_rows();
            if self.extra.popup{self.refresh_popup(node);}
        }
        if self.extra.updated_at.is_some_and(|t|t.elapsed()>=UPDATED_FOR){self.extra.updated_at=None;changed=true;}
        let finished=crate::official_mods::finished();
        if finished!=self.extra.imports_seen{
            self.extra.imports_seen=finished;
            self.catalog=Catalog::scan(&modding::directory(&self.root));self.icons_dirty=true;
            // (Rows, the greyed BTD6 mods included, come from the new import.)
            // (A download that was waiting stays selected as the mod it became.)
            let code=self.focus.and_then(|i|self.rows.get(i)).and_then(|r|r.community.clone());
            self.load_rows();
            if let Some(i)=code.and_then(|c|self.rows.iter().position(|r|r.community.as_deref()==Some(c.as_str()))){self.focus=Some(i);}
            changed=true;
        }
        if changed{if self.extra.cb{self.refresh_browser(node);}else{self.refresh_list(node);}}
    }
    /// The listed mods whose rows are on screen (laid out inside the list's mask), then a few
    /// rows ahead, and the picked one: whose packages to preview.
    fn visible_listed(&self,node:&Node)->Vec<String>{
        let Some(Ok(l))=&self.extra.listing else{return Vec::new()};
        let shown=crate::community_mods::view(l,&self.query,self.extra.listing_sort);
        let limit=self.extra.listing_limit.max(LISTING_PAGE).min(shown.len());
        let mut out:Vec<String>=self.extra.listing_pick.iter().cloned().collect();
        let mut last=None;
        for (k,m) in shown.iter().take(limit).enumerate(){
            let on=node.find(&format!("{LIST}/Lst{k}")).is_some_and(|n|n.screen.w>0.0&&n.screen.h>0.0);
            if on{if !out.contains(&m.id){out.push(m.id.clone());}last=Some(k);}
        }
        if let Some(k)=last{
            for m in shown.iter().take(limit).skip(k+1).take(crate::community_mods::LOOKAHEAD){if !out.contains(&m.id){out.push(m.id.clone());}}
        }
        out
    }
    /// The sprite for an icon (asking the painter for it), else the Mods icon until it is ready.
    fn icon_sprite(&self,icon:Option<&crate::mod_icon::Icon>)->String{
        let Some(icon)=icon else{return MODS_BUTTON_SPRITE.to_owned()};
        let key=self.extra.painter.request(&self.root,icon);
        if self.extra.icons_ready.contains(&key){crate::mod_icon::sprite_name(&key)}else{MODS_BUTTON_SPRITE.to_owned()}
    }
    fn listed_icon(&self,code:&str)->(Option<crate::community_mods::Preview>,String){
        let p=self.extra.previews.get(&self.root,code)
            .or_else(||self.extra.downloads.iter().find(|m|m.code==code).map(|m|m.preview.clone()));
        let icon=p.as_ref().and_then(|p|p.icon.as_ref()).and_then(crate::mod_icon::Icon::parse);
        let sprite=self.icon_sprite(icon.as_ref());
        (p,sprite)
    }
    /// Remove (Mod Manager, a community download): the download, its import, and its place in the
    /// enabled list.
    /// A row's newer version (ModItemViewModel.HasNewerVersion): only downloads (a code) and
    /// catalogue installs have one; mods made by hand never do.
    fn newer_of(&self,card:&Card)->Option<NewerOf>{
        if let Some(code)=&card.community{return crate::mod_updates::nk_newer(&self.root,code).map(NewerOf::Nk);}
        if card.btd6||card.error.is_some(){return None;}
        card.id.as_ref().and_then(|id|crate::mod_updates::catalog_newer(&self.root,id)).map(NewerOf::Catalog)
    }
    /// A row's Update: an NK download opens its newer version's page, whose Add reads Update
    /// (ModItemViewModel.OpenNewerVersion -> CreationHubService.ShowNewerVersionAsync); a
    /// catalogue mod installs its new zip (checked against the index's size and SHA-256).
    fn update_row(&mut self,node:&mut Node,i:usize){
        let Some(card)=self.rows.get(i) else{return};
        match self.newer_of(card){
            Some(NewerOf::Nk(n))=>{self.show_browser(node);self.extra.cb_page_of=Some(n.code);self.notice=None;self.refresh_browser(node);}
            Some(NewerOf::Catalog(m))=>{
                if self.extra.installing.is_some(){return;}
                self.extra.installing=Some(m.id.clone());self.extra.updating=Some(m.id.clone());
                self.notice=Some("Updating...".into());self.worker().install(m);self.refresh_popup(node);
            }
            None=>{}
        }
    }
    fn remove_download(&mut self,code:&str,name:&str){
        match crate::community_mods::remove(&self.root,code){
            Ok(ids)=>{
                let before=self.selected.len();
                for id in &ids{self.selected.remove(id);}
                if self.selected.len()!=before{let mut v:Vec<_>=self.selected.iter().cloned().collect();v.sort();self.pending=Some(v);}
                self.catalog=Catalog::scan(&modding::directory(&self.root));self.icons_dirty=true;
                self.notice=Some(format!("Removed {name} ({code})."));
            }
            Err(e)=>self.notice=Some(e),
        }
    }
}
pub(crate) fn open_folder(path:&Path)->Result<(),String>{
    std::fs::create_dir_all(path).map_err(|_|"Could not create the Mods folder.".to_owned())?;
    #[cfg(target_os="windows")] let mut command=std::process::Command::new("explorer.exe");
    #[cfg(target_os="macos")] let mut command=std::process::Command::new("open");
    #[cfg(not(any(target_os="windows",target_os="macos")))] let mut command=std::process::Command::new("xdg-open");
    command.arg(path).spawn().map(|_|()).map_err(|_|"Could not open the Mods folder. It is next to BTD6.exe.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modding::{Entry,Manifest};
    use serde_json::json;
    #[test]
    fn creator_hub_ages_step_as_creator_hub_text_does(){
        let h=3600;let d=24*h;
        assert_eq!(hub_ago(59*60,0),"Just now");
        assert_eq!(hub_ago(2*h+1800,1),"Last edited 2h ago");
        assert_eq!(hub_ago(d+h,2),"CONTINUE - LAST EDITED yesterday");
        assert_eq!(hub_ago(5*d,0),"5 days ago");
        assert_eq!(hub_ago(10*d,1),"Last edited last week");
        assert_eq!(hub_ago(20*d,0),"2 weeks ago");
        assert_eq!(hub_ago(40*d,2),"CONTINUE - LAST EDITED last month");
        assert_eq!(hub_ago(95*d,0),"3 months ago");
        assert_eq!((hub_drafts_text(0),hub_drafts_text(1),hub_drafts_text(4)),("None".to_owned(),"1 draft".to_owned(),"4 drafts".to_owned()));
        assert_eq!((hub_assets_text(1),hub_assets_text(0)),("1 asset".to_owned(),"0 assets".to_owned()));
    }
    #[test]
    fn the_mod_manager_popup_is_the_games_prefab_with_its_toggles_order_and_ok(){
        let base=std::env::temp_dir().join(format!("rusttd6-mm-popup-{}",std::process::id()));
        let _=std::fs::remove_dir_all(&base);
        let root=base.join("local_extracted");std::fs::create_dir_all(root.join("ui/prefabs")).unwrap();
        fn n(name:&str,children:Vec<serde_json::Value>)->serde_json::Value{json!({"name":name,"active":true,"children":children})}
        let row=n("SubscribedModItem",vec![n("Button",vec![n("EditMod",vec![n("EditButton",vec![])]),
            n("ListOrderButtons",vec![n("MoveUpButton",vec![]),n("MoveDownButton",vec![])]),
            n("Content",vec![n("ImageGroup",vec![n("Mask",vec![n("Img",vec![]),n("LoadingSpinner",vec![])])]),n("ModNameTxt",vec![])]),
            n("ActionButtons",vec![n("ModEnabledToggle",vec![n("InsertImage",vec![n("Tick",vec![])])])])])]);
        let mm=n("ModManagerUI",vec![n("Close",vec![]),n("Panel",vec![n("BG",vec![]),n("SubHeader",vec![n("SubHeaderTxt",vec![])]),
            n("List",vec![n("Mask",vec![n("Sorter",vec![row])])]),n("Buttons",vec![n("OkButton",vec![n("ConfirmText",vec![])])]),
            n("AllModsToggle",vec![n("Anim",vec![n("BtnOn",vec![]),n("Bg",vec![])])])])]);
        std::fs::write(root.join("ui/prefabs/ModManagerUI.json"),mm.to_string()).unwrap();
        let mods=modding::directory(&root);
        for id in ["btd6-a","btd6-b"]{
            let d=mods.join(id);std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join(".btd6_official.json"),json!({"source":base.join("x").join(format!("{id}.json")).to_string_lossy()}).to_string()).unwrap();
        }
        let (mut browser,mut node)=fixture(vec![entry("btd6-a"),entry("btd6-b"),entry("plain")],HashSet::new());
        browser.root=root.clone();
        assert!(browser.graft_manager(&mut node));browser.set_view(&mut node,true);browser.rebuild(&mut node);
        assert!(node.find(&format!("{BASE}/ModManager")).unwrap().active);
        // Only the BTD6-format mods, as SubscribedModItem rows named by card.
        let a=browser.rows.iter().position(|c|c.key=="btd6-a").unwrap();
        let b=browser.rows.iter().position(|c|c.key=="btd6-b").unwrap();
        assert_eq!(node.find(&format!("{LIST}/Mod{a}/Button/Content/ModNameTxt")).unwrap().name,"ModNameTxt");
        // RustTD6's own mods are in the same list, after a group line for each kind.
        let plain=browser.rows.iter().position(|c|c.key=="plain").unwrap();
        assert!(node.find(&format!("{LIST}/Mod{plain}")).is_some());assert!(node.find(&format!("{LIST}/Group")).is_some());
        click(&mut browser,&mut node,&format!("{LIST}/Mod{a}/Button/ActionButtons/ModEnabledToggle"));
        assert_eq!(browser.pending.take().unwrap(),vec!["btd6-a"]);
        assert!(node.find(&format!("{LIST}/Mod{a}/Button/ActionButtons/ModEnabledToggle/InsertImage/Tick")).unwrap().active);
        // AllModsToggle flips the all-mods switch only: every mod's own state is kept.
        click(&mut browser,&mut node,&format!("{BASE}/ModManager/Panel/AllModsToggle"));
        assert_eq!(browser.take_all_mods(),Some(true));assert!(browser.pending.is_none());
        // Move Down on the top row: saved, and the game data applies in that order.
        click(&mut browser,&mut node,&format!("{LIST}/Mod{a}/Button/ListOrderButtons/MoveDownButton"));
        assert_eq!(read_order(&root)[..2],["btd6-b".to_owned(),"btd6-a".to_owned()]);
        let _=b;
        // Scrolled-off ModManager rows outside Panel/List/Mask do not intercept clicks.
        browser.selected.insert("btd6-b".to_owned());
        let b_now=browser.rows.iter().position(|c|c.key=="btd6-b").unwrap();
        let mask_path=format!("{BASE}/ModManager/Panel/List/Mask");
        let b_toggle=format!("{LIST}/Mod{b_now}/Button/ActionButtons/ModEnabledToggle");
        node.find_mut(&mask_path).unwrap().screen=Rect::new(0.0,200.0,600.0,300.0);
        node.find_mut(&b_toggle).unwrap().screen=Rect::new(20.0,20.0,50.0,50.0);
        assert!(!browser.click(&mut node,vec2(30.0,30.0)));
        assert!(browser.selected.contains("btd6-b"));
        node.find_mut(&b_toggle).unwrap().screen=Rect::new(20.0,220.0,50.0,50.0);
        assert!(browser.click(&mut node,vec2(30.0,230.0)));
        assert!(!browser.selected.contains("btd6-b"));
        click(&mut browser,&mut node,&format!("{BASE}/ModManager/Panel/Buttons/OkButton"));
        assert!(browser.take_close());
        let _=std::fs::remove_dir_all(&base);
    }
    #[test]
    fn the_content_browser_pages_cards_from_the_listing_and_adds_by_code(){
        let base=std::env::temp_dir().join(format!("rusttd6-cb-{}",std::process::id()));
        let _=std::fs::remove_dir_all(&base);
        let root=base.join("local_extracted");std::fs::create_dir_all(root.join("ui/prefabs")).unwrap();
        fn n(name:&str,children:Vec<serde_json::Value>)->serde_json::Value{json!({"name":name,"active":true,"children":children})}
        fn t(name:&str)->serde_json::Value{json!({"name":name,"active":true,"comps":[{"type":"TextMeshProUGUI","enabled":true,"m_text":"","m_fontSize":55}]})}
        let vl=n("VerticalLayout",vec![n("SearchBar",vec![n("SearchPanel",vec![n("SearchField",vec![n("Text Area",vec![n("SearchPlaceholder",vec![]),n("SearchText",vec![])])])])]),
            n("FiltersBar",vec![n("FiltersLayout",vec![n("ModsTog",vec![n("Bg",vec![]),n("BgSelected",vec![])])])]),
            n("ScrollArea",vec![n("FoundNothingTxt",vec![]),n("SearchingImg",vec![]),n("Viewport",vec![n("GridLayoutGroup",vec![])])])]);
        let scene=n("ContentBrowserUI",vec![n("Canvas",vec![n("ContentBrowser",vec![n("Container",vec![
            n("TopTabs",vec![n("ContentBrowserTab",vec![n("Bg",vec![]),n("BgSelected",vec![])]),n("LibraryTab",vec![n("Bg",vec![]),n("BgSelected",vec![])])]),
            n("CenterGroup",vec![vl]),n("FlavorDropdown",vec![t("Text")]),n("RefreshBtn",vec![]),
            n("Pagination",vec![n("PreviousPageBtn",vec![]),t("PageTxt"),n("NextPageBtn",vec![])]),n("ButtonsGroup",vec![n("CreateBtn",vec![])])])])])]);
        let card=n("ModTemplate",vec![n("Background",vec![t("ChalNameTxt"),n("CreatorGroup",vec![t("AuthorNameTxt")]),n("MapGroup",vec![n("MapMask",vec![n("MapImg",vec![]),n("MapLoadingSpinner",vec![])]),
            n("ModInfo",vec![n("InstalledIcon",vec![])])]),n("SecondaryActions",vec![t("RatingTxt"),n("FavouriteToggle",vec![n("Background",vec![n("Checkmark",vec![])])])])])]);
        std::fs::write(root.join("ui/prefabs/ContentBrowserUI.json"),scene.to_string()).unwrap();
        std::fs::write(root.join("ui/prefabs/ContentBrowserModPanel.json"),card.to_string()).unwrap();
        let (mut browser,mut node)=fixture(Vec::new(),HashSet::new());
        browser.root=root.clone();
        assert!(browser.graft_browser(&mut node));
        let mods:Vec<_>=(0..20u64).map(|i|json!({"id":format!("MODA{}XY",(b'A'+i as u8) as char),"name":format!("Mod {i}"),"created":format!("2026-11-{:02}T00:00:00Z",i+1),"plays":0,"upvotes":100-i})).collect();
        browser.extra.listing_file=true;
        browser.extra.listing=Some(crate::community_mods::parse_listing(json!({"community_version":1,"updated":"2026-12-02T00:00:00Z","total":20,"mods":mods}).to_string().as_bytes()));
        browser.show_browser(&mut node);
        let cb=format!("{BASE}/ContentBrowser/Container");let grid=format!("{cb}/CenterGroup/VerticalLayout/ScrollArea/Viewport/GridLayoutGroup");
        assert!(node.find(&format!("{BASE}/ContentBrowser")).unwrap().active);
        // Social's Play opens the page on this browser (entry 1), the Mod Manager button on the popup (0).
        browser.set_view(&mut node,true);assert!(!browser.extra.cb);
        browser.set_entry(&mut node,1,true);assert!(browser.extra.cb);
        assert!(node.find(&format!("{BASE}/ContentBrowser")).unwrap().active);
        browser.set_entry(&mut node,0,false);browser.reopen(&mut node);assert!(!browser.extra.cb);
        browser.set_entry(&mut node,1,false);browser.reopen(&mut node);assert!(browser.extra.cb);
        let name=|node:&Node,k:usize|node.find(&format!("{grid}/Card{k}/Background/ChalNameTxt")).and_then(|n|n.txt.as_ref().map(|t|t.text.clone()));
        assert_eq!(name(&node,0).as_deref(),Some("Mod 0"));assert!(name(&node,8).is_none());
        assert_eq!(node.find(&format!("{grid}/Card0/Background/CreatorGroup/AuthorNameTxt")).unwrap().txt.as_ref().unwrap().text,"MODAAXY");
        assert_eq!(node.find(&format!("{cb}/Pagination/PageTxt")).unwrap().txt.as_ref().unwrap().text,"Page 1 of 3");
        // A heart is its own action and favourites survive offline paging.
        let heart=format!("{grid}/Card0/Background/SecondaryActions/FavouriteToggle");
        click(&mut browser,&mut node,&heart);
        assert!(browser.extra.cb_page_of.is_none());
        assert!(node.find(&format!("{heart}/Background/Checkmark")).unwrap().active);
        let online=browser.extra.listing.take();
        click(&mut browser,&mut node,&format!("{cb}/TopTabs/LibraryTab"));
        assert_eq!(name(&node,0).as_deref(),Some("Mod 0"));
        assert!(name(&node,1).is_none());
        click(&mut browser,&mut node,&heart);
        assert!(name(&node,0).is_none());
        browser.extra.listing=online;
        click(&mut browser,&mut node,&format!("{cb}/TopTabs/ContentBrowserTab"));
        click(&mut browser,&mut node,&format!("{cb}/Pagination/NextPageBtn"));
        assert_eq!(name(&node,8).as_deref(),Some("Mod 8"));
        // The sort dropdown steps to the next order (Newest); search narrows the list.
        click(&mut browser,&mut node,&format!("{cb}/FlavorDropdown"));
        assert_eq!(name(&node,0).as_deref(),Some("Mod 19"));
        click(&mut browser,&mut node,&format!("{cb}/CenterGroup/VerticalLayout/SearchBar/SearchPanel/SearchField"));
        assert!(browser.extra.cb_focus);
        browser.browser_text(&mut node,"Mod 17",false,false);
        assert_eq!(name(&node,0).as_deref(),Some("Mod 17"));assert!(name(&node,1).is_none());
        // A bad code is refused before any request.
        browser.extra.cb_query.clear();browser.browser_text(&mut node,"ABC",false,true);
        assert!(browser.extra.community.busy.is_none());
        // Create opens the Mod Editor; a card opens the mod's page on RustTD6's screen.
        click(&mut browser,&mut node,&format!("{cb}/ButtonsGroup/CreateBtn"));
        assert_eq!(browser.take_editor_request(),Some(None));
        browser.extra.cb_query.clear();browser.refresh_browser(&mut node);
        click(&mut browser,&mut node,&format!("{grid}/Card0"));
        assert!(!browser.extra.cb);assert!(browser.extra.listing_pick.is_some());assert!(browser.filter==ModFilter::Browse);
        // Entering an unlisted share code opens the preview without installing anything.
        let view = node.find_mut(&format!("{BASE}/ContentBrowser")).unwrap();
        view.children.push(Node::from_json(&n(MOD_PAGE, vec![])));
        browser.extra.mod_page = true;
        browser.show_browser(&mut node);
        browser.extra.cb_query.clear();
        browser.browser_text(&mut node, "https://join.btd6.com/Mod/ZOOOZZZ", false, true);
        assert_eq!(browser.extra.cb_page_of.as_deref(), Some("ZOOOZZZ"));
        assert!(browser.extra.community.busy.is_none());
        assert!(node.find(&format!("{BASE}/ContentBrowser/{MOD_PAGE}")).unwrap().active);

        let _=std::fs::remove_dir_all(&base);
    }
    #[test]
    fn the_challenges_tab_pages_chunks_opens_by_code_and_plays(){
        use crate::community_index as ci;
        let base=std::env::temp_dir().join(format!("rusttd6-cb-chal-{}",std::process::id()));
        let _=std::fs::remove_dir_all(&base);
        let root=base.join("local_extracted");std::fs::create_dir_all(root.join("ui/prefabs")).unwrap();
        fn n(name:&str,children:Vec<serde_json::Value>)->serde_json::Value{json!({"name":name,"active":true,"children":children})}
        fn t(name:&str)->serde_json::Value{json!({"name":name,"active":true,"comps":[{"type":"TextMeshProUGUI","enabled":true,"m_text":"","m_fontSize":55}]})}
        let tog=|name:&str|n(name,vec![n("Bg",vec![]),n("BgSelected",vec![])]);
        let vl=n("VerticalLayout",vec![n("SearchBar",vec![n("SearchPanel",vec![n("SearchField",vec![n("Text Area",vec![n("SearchPlaceholder",vec![]),n("SearchText",vec![])])])])]),
            n("FiltersBar",vec![n("FiltersLayout",vec![tog("ChallengesTog"),tog("ModsTog")])]),
            n("ScrollArea",vec![n("FoundNothingTxt",vec![]),n("SearchingImg",vec![]),n("Viewport",vec![n("GridLayoutGroup",vec![])])])]);
        let scene=n("ContentBrowserUI",vec![n("Canvas",vec![n("ContentBrowser",vec![n("Container",vec![
            n("TopTabs",vec![tog("ContentBrowserTab"),tog("LibraryTab")]),
            n("CenterGroup",vec![vl]),n("FlavorDropdown",vec![t("Text")]),n("RefreshBtn",vec![]),
            n("Pagination",vec![n("PreviousPageBtn",vec![]),t("PageTxt"),n("NextPageBtn",vec![])]),n("ButtonsGroup",vec![n("CreateBtn",vec![])])])])])]);
        let mod_card=n("ModTemplate",vec![n("Background",vec![t("ChalNameTxt")])]);
        let chal_card=n("ChallengeTemplate",vec![n("Background",vec![t("ChalNameTxt"),n("MapGroup",vec![n("MapMask",vec![json!({"name":"MapImg","active":true,"comps":[{"type":"Image","enabled":true}]})])]),
            n("CreatorGroup",vec![t("AuthorNameTxt")]),n("SecondaryActions",vec![t("RatingTxt")])]),
            n("PlayButton",vec![n("LoadingIcon",vec![]),n("ContinueBtn",vec![]),n("PlayBtn",vec![])])]);
        std::fs::write(root.join("ui/prefabs/ContentBrowserUI.json"),scene.to_string()).unwrap();
        std::fs::write(root.join("ui/prefabs/ContentBrowserModPanel.json"),mod_card.to_string()).unwrap();
        std::fs::write(root.join("ui/prefabs/ContentBrowserChallengePanel.json"),chal_card.to_string()).unwrap();
        std::fs::write(root.join("ui/mapset.json"),r#"[{"id":"Tutorial","difficulty":0,"sprite":"MapSelectMonkeyMeadowButton"}]"#).unwrap();
        let (mut browser,mut node)=fixture(Vec::new(),HashSet::new());
        browser.root=root.clone();
        assert!(browser.graft_browser(&mut node));
        browser.extra.listing_file=true;browser.extra.listing=Some(Ok(crate::community_mods::parse_listing(br#"{"community_version":1,"mods":[]}"#).unwrap()));
        // Ten challenges in chunks of 8: the first chunk loaded, the second not yet.
        let index=browser.chal_index();
        index.pager.meta=Some(ci::parse_meta(ci::Kind::Challenges,br#"{"index":"challenges","chunk_size":8,"sorts":{"newest":{"count":10,"chunks":2}}}"#));
        let items:Vec<String>=(0..8).map(|i|format!(r#"{{"id":"CHAL{}AB","name":"Challenge {i}","map":"Tutorial","plays":1,"upvotes":{}}}"#,(b'A'+i as u8) as char,100+i)).collect();
        let chunk=format!(r#"{{"index":"challenges","sort":"newest","n":0,"items":[{}]}}"#,items.join(","));
        index.pager.insert("newest",0,ci::parse_chunk(ci::Kind::Challenges,"newest",0,8,chunk.as_bytes()));
        browser.extra.chal_sort=0;
        browser.show_browser(&mut node);
        let cb=format!("{BASE}/ContentBrowser/Container");let vl=format!("{cb}/CenterGroup/VerticalLayout");let grid=format!("{vl}/ScrollArea/Viewport/GridLayoutGroup");
        click(&mut browser,&mut node,&format!("{vl}/FiltersBar/FiltersLayout/ChallengesTog"));
        assert!(browser.extra.cb_chal);
        let txt=|node:&Node,path:&str|node.find(path).and_then(|n|n.txt.as_ref().map(|t|t.text.clone()));
        assert_eq!(txt(&node,&format!("{grid}/Card0/Background/ChalNameTxt")).as_deref(),Some("Challenge 0"));
        // The creator line stays empty until the profile arrives.
        assert_eq!(txt(&node,&format!("{grid}/Card0/Background/CreatorGroup/AuthorNameTxt")).as_deref(),Some(""));
        assert_eq!(txt(&node,&format!("{grid}/Card0/Background/SecondaryActions/RatingTxt")).as_deref(),Some("100"));
        assert_eq!(node.find(&format!("{grid}/Card0/Background/MapGroup/MapMask/MapImg")).and_then(|n|n.img.as_ref()).and_then(|i|i.sprite.clone()).as_deref(),Some("MapSelectMonkeyMeadowButton"));
        assert!(!node.find(&format!("{cb}/ButtonsGroup")).unwrap().active);
        // The whole sort pages (10 = 2 pages); page 2 waits for its chunk (spinner, no cards).
        assert_eq!(txt(&node,&format!("{cb}/Pagination/PageTxt")).as_deref(),Some("Page 1 of 2"));
        click(&mut browser,&mut node,&format!("{cb}/Pagination/NextPageBtn"));
        assert!(node.find(&format!("{grid}/Card8")).is_none());
        assert!(node.find(&format!("{vl}/ScrollArea/SearchingImg")).unwrap().active);
        let want=(browser.extra.cb_page+2)*8;assert_eq!(browser.chal_index().pager.next_chunk("newest",want),Some(1));
        click(&mut browser,&mut node,&format!("{cb}/Pagination/PreviousPageBtn"));
        // A kept copy answers at once (unit tests never go online); the card's Play starts it.
        let body=json!({"name":"Challenge 0","id":"CHALAAB","map":"Tutorial","mode":"Standard","difficulty":"Medium","startingCash":5000,"maxTowers":2,"_opened":true,
            "_bloonModifiers":{},"_towers":[{"tower":"DartMonkey","max":-1}]});
        let dir=ci::challenge_folder(&root);
        ci::fetch_challenge_with(&dir,"CHALAAB",crate::community_mods::now(),|_|Ok(rrbtd6_coop::codes::Fetched{status:200,etag:None,body:json!({"success":true,"body":body}).to_string().into_bytes()})).unwrap();
        click(&mut browser,&mut node,&format!("{grid}/Card0/PlayButton"));
        let (p,code)=browser.take_play_request().flatten().expect("Play starts the challenge");
        assert_eq!(code,"CHALAAB");
        assert_eq!((p.map.as_str(),p.mode.as_str(),p.challenge.cash,p.challenge.max_towers),("tutorial","Medium",5000,2));
        // A code typed in the search opens that challenge; Back closes it; Library lists it.
        browser.extra.chal_open=None;
        browser.extra.cb_focus=true;browser.browser_text(&mut node,"https://join.btd6.com/Challenge/CHALAAB",false,true);
        assert_eq!(browser.extra.chal_open.as_deref(),Some("CHALAAB"));
        assert!(matches!(browser.extra.chal_body,Some(Ok(_))));
        assert!(browser.dismiss(&mut node));assert!(browser.extra.chal_open.is_none());
        click(&mut browser,&mut node,&format!("{cb}/TopTabs/LibraryTab"));
        assert_eq!(browser.chal_list().iter().map(|m|m.id.as_str()).collect::<Vec<_>>(),["CHALAAB"]);
        // Back to Mods.
        click(&mut browser,&mut node,&format!("{vl}/FiltersBar/FiltersLayout/ModsTog"));
        assert!(!browser.extra.cb_chal);
        let _=std::fs::remove_dir_all(&base);
    }
    #[test]
    fn mod_manager_lists_btd6_mods_apart_with_order_buttons_and_plain_reasons(){
        let base=std::env::temp_dir().join(format!("rusttd6-mod-manager-{}",std::process::id()));
        let _=std::fs::remove_dir_all(&base);
        let root=base.join("local_extracted");std::fs::create_dir_all(&root).unwrap();
        let mods=modding::directory(&root);
        for (id,code) in [("btd6-a","AAAAAAA"),("btd6-b","BBBBBBB")]{
            let d=mods.join(id);std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join(".btd6_official.json"),json!({"source":base.join(crate::community_mods::FOLDER).join(format!("{code}.json")).to_string_lossy()}).to_string()).unwrap();
        }
        std::fs::write(mods.join(".btd6_official_import.json"),json!({"imported":[],"skipped":[
            {"source":base.join("x/PlayerCreations_1/c.json").to_string_lossy(),"name":"Broken","why":["modifier rules (x) aren't supported yet"]}]}).to_string()).unwrap();
        let (mut browser,mut node)=fixture(vec![entry("btd6-a"),entry("btd6-b"),entry("plain")],HashSet::new());
        browser.root=root.clone();browser.rebuild(&mut node);
        // The two imports, the greyed one and the RustTD6 mod (the Mod Manager lists all).
        let names:Vec<String>=browser.rows.iter().map(|c|c.name.clone()).collect();
        for n in ["btd6-a","btd6-b","Broken","plain"]{assert!(names.iter().any(|m|m==n),"{n} in {names:?}");}
        assert_eq!(browser.rows.iter().find(|c|c.key=="btd6-a").unwrap().community.as_deref(),Some("AAAAAAA"));
        let broken=browser.rows.iter().position(|c|c.name=="Broken").unwrap();
        browser.focus=Some(broken);browser.details(&mut node);
        let why=node.find(&format!("{DETAILS}/ImportState")).unwrap().txt.as_ref().unwrap().text.clone();
        assert!(why.contains("can't reproduce exactly yet"),"{why}");
        // Order: a swap of the first two is saved.
        let (a,b)=(browser.rows.iter().position(|c|c.key=="btd6-a").unwrap(),browser.rows.iter().position(|c|c.key=="btd6-b").unwrap());
        browser.swap_rows(a,b);
        let order=read_order(&root);
        assert!(order.iter().position(|k|k=="btd6-b")<order.iter().position(|k|k=="btd6-a"),"{order:?}");
        // A community import's details have Remove.
        let a=browser.rows.iter().position(|c|c.key=="btd6-a").unwrap();
        browser.focus=Some(a);browser.details(&mut node);
        assert!(node.find(&format!("{DETAILS}/Header/RemoveCommunity")).is_some());
        assert_eq!(plain_reason("bad CRC - expected 0"),"Its package file is damaged. Remove it and add it again.");
        assert!(plain_reason("modifier rules on a TowerFamilyModel (editor) aren't supported yet").contains("new tower"));
        assert_eq!(plain_reason("changes TowerModel.ignoreStun, FreezeModel.percentChanceToFreeze, which RustTD6's game data doesn't read yet (the game would change and RustTD6 wouldn't)"),
            "It changes \u{201c}ignore stun\u{201d} (tower), \u{201c}percent chance to freeze\u{201d} (freeze), which RustTD6 can't do yet.");
        assert!(plain_reason("seed 'x' isn't ported yet (its builder)").contains("can't reproduce exactly yet"));
        let same:Vec<String>=vec!["no such field".into();5];
        assert_eq!(plain_reasons(&same).lines().count(),1);
        let many:Vec<String>=(0..12).map(|i|format!("operation {i}: reason {i}")).collect();
        let list=plain_reasons(&many);
        assert_eq!(list.lines().count(),MAX_REASONS+1,"{list}");assert!(list.ends_with("...and 4 more."),"{list}");
        let _=std::fs::remove_dir_all(&base);
    }
    #[test]
    fn clicking_another_field_or_closing_the_details_commits_once(){
        let manifest=Manifest::parse(include_bytes!("../../mods/practice-start/mod.json")).unwrap();
        let (mut browser,mut node)=fixture(vec![Entry{folder:"practice".into(),manifest:Ok(manifest)}],HashSet::new());
        click(&mut browser,&mut node,&format!("{DETAILS}/starting_cash/Input"));
        browser.edit_text(&mut node,"250000",false,false);
        click(&mut browser,&mut node,&format!("{DETAILS}/starting_lives/Input"));
        assert_eq!(browser.edit.as_ref().unwrap().key,"starting_lives");
        assert_eq!(browser.pending_settings.take().unwrap()["practice-start"]["starting_cash"],json!(250000.0));
        browser.edit_text(&mut node,"300",false,false);
        // (Closing the details, a click beside them over the Mod Manager, commits too.)
        browser.show_mm_details(&mut node,None);
        assert!(browser.edit.is_none());assert!(browser.pending.is_none());
        assert_eq!(browser.pending_settings.take().unwrap()["practice-start"]["starting_lives"],json!(300.0));
    }
    #[test]
    fn typed_settings_validate_commit_and_cancel_without_enabling_the_mod(){
        let manifest=Manifest::parse(include_bytes!("../../mods/practice-start/mod.json")).unwrap();
        let (mut browser,mut node)=fixture(vec![Entry{folder:"practice".into(),manifest:Ok(manifest)}],HashSet::new());
        browser.begin_edit(&mut node,"starting_cash");browser.edit_text(&mut node,"250000",false,false);
        assert!(browser.commit_edit(&mut node));
        assert_eq!(browser.pending_settings.take().unwrap()["practice-start"]["starting_cash"],json!(250000.0));
        assert!(browser.selected.is_empty());assert!(browser.pending.is_none());
        browser.begin_edit(&mut node,"starting_cash");browser.edit_text(&mut node,"250001",false,false);
        assert!(!browser.commit_edit(&mut node));assert!(browser.pending_settings.is_none());assert!(browser.edit.is_some());
        assert!(node.find(FOOTER).unwrap().active);assert!(browser.cancel_edit(&mut node));
        assert_eq!(browser.rows[0].rules.starting_cash,Some(250000.0));
        browser.begin_edit(&mut node,"starting_lives");browser.edit_text(&mut node,"",true,false);
        assert!(!browser.commit_edit(&mut node));browser.edit_text(&mut node,"300",false,true);
        assert!(browser.commit_edit(&mut node));assert_eq!(browser.rows[0].rules.starting_lives,Some(300.0));
        browser.begin_edit(&mut node,"starting_cash");browser.edit_text(&mut node,"250001",false,false);
        assert!(!browser.commit_edit(&mut node));
        click(&mut browser,&mut node,&format!("{DETAILS}/Header/ResetSettings"));
        assert!(browser.edit.is_none());assert!(browser.overrides.is_empty());
        assert!(browser.pending_settings.take().unwrap().is_empty());
    }
    #[test]
    fn local_icons_require_bounded_png_inside_the_mod_folder(){
        let unique=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let base=std::env::temp_dir().join(format!("rusttd6-mod-icon-{}-{unique}",std::process::id()));
        let root=base.join("local_extracted");let folder=base.join("mods/sample");
        std::fs::create_dir_all(&root).unwrap();std::fs::create_dir_all(&folder).unwrap();
        let file=folder.join("icon.png");
        assert!(mod_icon(&root,"sample",None).is_none());
        let png:&[u8]=&[137,80,78,71,13,10,26,10,0,0,0,13,73,72,68,82,0,0,0,1,0,0,0,1,8,6,0,0,0,31,21,196,137,0,0,0,13,73,68,65,84,120,156,99,80,120,80,240,31,0,5,4,2,112,97,176,11,51,0,0,0,0,73,69,78,68,174,66,96,130];
        std::fs::write(&file,png).unwrap();assert_eq!(mod_icon(&root,"sample",None),Some(file.canonicalize().unwrap()));
        assert!(mod_icon(&root,"..",None).is_none());
        let mut oversized=png.to_vec();oversized[16..20].copy_from_slice(&513u32.to_be_bytes());
        std::fs::write(&file,oversized).unwrap();assert!(mod_icon(&root,"sample",None).is_none());
        std::fs::write(&file,b"not a png").unwrap();assert!(mod_icon(&root,"sample",None).is_none());
        std::fs::remove_file(file).unwrap();std::fs::remove_dir(folder).unwrap();
        std::fs::remove_dir(base.join("mods")).unwrap();std::fs::remove_dir(root).unwrap();std::fs::remove_dir(base).unwrap();
    }
    fn fixture(entries:Vec<Entry>,selected:HashSet<String>)->(Browser,Node){
        fn chain(parts:&[&str])->serde_json::Value{
            let mut n=json!({"name":parts[0],"active":true});
            if parts.len()>1{n["children"]=json!([chain(&parts[1..])]);}n
        }
        let mut canvas=chain(&["Scene","Canvas","JukeboxScreen"]);
        canvas["children"][0]["children"][0]["children"]=json!([
            chain(&["AvailableTracks","Scroll","Container","Content"]),chain(&["Playlist","Scroll","Container","Content"]),
            {"name":"TrackPlayer","active":true}]);
        let node=Node::from_json(&canvas);
        let body=Node::from_json(&json!({"name":"Text","active":true,"comps":[{"type":"TextMeshProUGUI","enabled":true,"m_text":"","m_fontSize":55}]}));
        let mut template=block();template.children=vec![body.clone()];template.children[0].name="TrackName".into();
        let button=block();
        let mut browser=Browser{root:PathBuf::new(),catalog:Catalog{entries},selected,overrides:Overrides::new(),rows:Vec::new(),focus:None,
            query:String::new(),search_focus:false,filter:ModFilter::RustTD6,reset_list:false,edit:None,icons_dirty:true,template,button,body:body.clone(),title:body,notice:None,reset_details:false,pending:None,pending_settings:None,extra:Extra::default(),entry:0,
            carousel:crate::welcome_popup::Carousel::built(),design:Vec::new()};
        // (Opened on the first mod's details, as its gear in the Mod Manager does.)
        browser.load_rows();browser.extra.mm_details=true;browser.focus=(!browser.rows.is_empty()).then_some(0);
        let mut node=node;browser.rebuild(&mut node);(browser,node)
    }
    fn entry(id:&str)->Entry{
        Entry{folder:id.into(),manifest:Manifest::parse(&serde_json::to_vec(&json!({"api_version":1,"id":id,"name":id,"version":"1",
            "on_new_sandbox":{"starting_cash":100000}})).unwrap())}
    }
    fn click(browser:&mut Browser,node:&mut Node,path:&str){
        // (Without the grafted popup: a row's switch, or its gear, as the Mod Manager's.)
        if browser.extra.mm_row.is_none()&& let Some(rest)=path.strip_prefix(&format!("{LIST}/Mod")){
            let (i,toggle)=match rest.strip_suffix("/Toggle"){Some(i)=>(i,true),None=>(rest,false)};
            let i:usize=i.parse().unwrap();
            if toggle{browser.toggle(node,i);}else{browser.focus=Some(i);browser.reset_details=true;browser.rebuild(node);}
            return;
        }
        node.find_mut(path).unwrap().screen=Rect::new(10.0,10.0,40.0,40.0);
        assert!(browser.click(node,vec2(20.0,20.0))||(path.starts_with(DETAILS)&&browser.click_details(node,vec2(20.0,20.0))),"{path}");
        // A real layout replaces every rect after the action.
        if let Some(n)=node.find_mut(path){n.screen=Rect::default();}
    }
    #[test]
    fn a_catalogue_mods_page_shows_its_screenshots_and_no_empty_boxes(){
        fn n(name:&str,children:Vec<serde_json::Value>)->serde_json::Value{json!({"name":name,"active":true,"children":children})}
        let art=|i:usize|json!({"url":format!("https://raw.githubusercontent.com/x/y/main/mods/m/gallery/{i}.png"),"size":10,"sha256":"0".repeat(64)});
        let entry=|gallery:Vec<serde_json::Value>|crate::mod_catalog::parse_index(json!({"index_version":1,"mods":[{"id":"m","name":"M","version":"1.0.0","api_version":1,
            "description":"d","author":"a","folder":"m","download":"https://github.com/x/y/releases/download/v/m.zip","size":10,"sha256":"0".repeat(64),"gallery":gallery}]}).to_string().as_bytes()).unwrap().mods.remove(0);
        let mut node=Node::from_json(&n("Page",vec![n("ModContent",vec![n("ContentTitle",vec![]),n("ModContentPreview",vec![n("ContentLayout",vec![n("Template",vec![])])])]),
            n("Info",vec![n("Panel",vec![n("Bg",vec![]),n("Bg",vec![])])])]));
        let (mut browser,_)=fixture(Vec::new(),HashSet::new());
        for i in 0..2{browser.extra.art_ready.insert(format!("mod-catalog/m/g{i}"));}
        let shots=|node:&Node|node.find("ModContent/ModContentPreview/ContentLayout").unwrap().children.len()-1;
        browser.show_screenshots(&mut node,"",&entry(vec![art(1),art(2),art(3)]));
        assert!(node.find("ModContent").unwrap().active&&!node.find("ModContent/ContentTitle").unwrap().active);
        // Two fit beside the picture; shown again, they aren't added twice.
        browser.show_screenshots(&mut node,"",&entry(vec![art(1),art(2),art(3)]));
        assert_eq!(shots(&node),2);
        browser.show_screenshots(&mut node,"",&entry(Vec::new()));
        assert!(!node.find("ModContent").unwrap().active);
        set_info_insets(&mut node,"Info",false);
        assert!(node.find("Info/Panel").unwrap().children.iter().all(|c|!c.active));
        set_info_insets(&mut node,"Info",true);
        assert!(node.find("Info/Panel").unwrap().children.iter().all(|c|c.active));
    }
    #[test]
    fn the_rusttd6_mods_tab_lists_the_catalogue_as_cards_and_marks_installed_ones(){
        let base=std::env::temp_dir().join(format!("rusttd6-cb-ours-{}",std::process::id()));
        let _=std::fs::remove_dir_all(&base);
        let root=base.join("local_extracted");std::fs::create_dir_all(root.join("ui/prefabs")).unwrap();
        fn n(name:&str,children:Vec<serde_json::Value>)->serde_json::Value{json!({"name":name,"active":true,"children":children})}
        fn t(name:&str)->serde_json::Value{json!({"name":name,"active":true,"comps":[{"type":"TextMeshProUGUI","enabled":true,"m_text":"","m_fontSize":55}]})}
        let tab=|name:&str|n(name,vec![n("Bg",vec![]),n("BgSelected",vec![]),t("Title")]);
        let vl=n("VerticalLayout",vec![n("SearchBar",vec![n("SearchPanel",vec![n("SearchField",vec![n("Text Area",vec![n("SearchPlaceholder",vec![]),n("SearchText",vec![])])])])]),
            n("FiltersBar",vec![n("FiltersLayout",vec![tab("ChallengesTog"),tab("OdysseysTog"),tab("MapsTog"),tab("ModsTog")])]),
            n("ScrollArea",vec![t("FoundNothingTxt"),n("SearchingImg",vec![]),n("Viewport",vec![n("GridLayoutGroup",vec![])])])]);
        let scene=n("ContentBrowserUI",vec![n("Canvas",vec![n("ContentBrowser",vec![n("Container",vec![
            n("TopTabs",vec![n("ContentBrowserTab",vec![n("Bg",vec![]),n("BgSelected",vec![])]),n("LibraryTab",vec![n("Bg",vec![]),n("BgSelected",vec![])])]),
            n("CenterGroup",vec![vl]),n("FlavorDropdown",vec![t("Text")]),n("RefreshBtn",vec![]),
            n("Pagination",vec![n("PreviousPageBtn",vec![]),t("PageTxt"),n("NextPageBtn",vec![])]),n("ButtonsGroup",vec![n("CreateBtn",vec![])])])])])]);
        let card=n("ModTemplate",vec![n("Background",vec![t("ChalNameTxt"),n("CreatorGroup",vec![t("AuthorNameTxt")]),n("MapGroup",vec![n("MapMask",vec![n("MapImg",vec![]),n("MapLoadingSpinner",vec![])]),
            n("ModInfo",vec![n("InstalledIcon",vec![]),n("UpdateAvailablePip",vec![])])]),n("SecondaryActions",vec![t("RatingTxt")])])]);
        std::fs::write(root.join("ui/prefabs/ContentBrowserUI.json"),scene.to_string()).unwrap();
        std::fs::write(root.join("ui/prefabs/ContentBrowserModPanel.json"),card.to_string()).unwrap();
        // "have" is installed (an older version: Update), "new" isn't.
        let (mut browser,mut node)=fixture(vec![Entry{folder:"have".into(),manifest:Manifest::parse(br#"{"api_version":1,"id":"have","name":"Have","version":"1.0.0"}"#)}],HashSet::new());
        browser.root=root.clone();
        assert!(browser.graft_browser(&mut node));
        let m=|id:&str,name:&str,v:&str|json!({"id":id,"name":name,"version":v,"api_version":1,"description":"About it","author":"Maker","folder":id,
            "download":"https://github.com/x/y/releases/download/v/m.zip","size":10,"sha256":"0".repeat(64)});
        browser.extra.index=Some(crate::mod_catalog::parse_index(json!({"index_version":1,"mods":[m("have","Have","1.1.0"),m("new","New One","2.0.0")]}).to_string().as_bytes()));
        browser.show_browser(&mut node);
        let cb=format!("{BASE}/ContentBrowser/Container");let vl=format!("{cb}/CenterGroup/VerticalLayout");let grid=format!("{vl}/ScrollArea/Viewport/GridLayoutGroup");
        // (The tab is the last: Challenges, Maps, Mods, RustTD6 Mods.)
        let layout=node.find(&format!("{vl}/FiltersBar/FiltersLayout")).unwrap();
        assert_eq!(layout.children.last().unwrap().name,"OdysseysTog");
        click(&mut browser,&mut node,&format!("{vl}/FiltersBar/FiltersLayout/OdysseysTog"));
        assert!(browser.extra.cb_ody);
        assert!(node.find(&format!("{vl}/FiltersBar/FiltersLayout/OdysseysTog/BgSelected")).unwrap().active);
        assert!(!node.find(&format!("{cb}/FlavorDropdown")).unwrap().active);
        let name=|node:&Node,k:usize|node.find(&format!("{grid}/Card{k}/Background/ChalNameTxt")).and_then(|n|n.txt.as_ref().map(|t|t.text.clone()));
        assert_eq!(name(&node,0).as_deref(),Some("Have"));assert_eq!(name(&node,1).as_deref(),Some("New One"));
        let shown=|node:&Node,k:usize,part:&str|node.find(&format!("{grid}/Card{k}/Background/MapGroup/ModInfo/{part}")).unwrap().active;
        assert!(shown(&node,0,"InstalledIcon")&&shown(&node,0,"UpdateAvailablePip"));
        assert!(!shown(&node,1,"InstalledIcon")&&!shown(&node,1,"UpdateAvailablePip"));
        // A card opens its page.
        click(&mut browser,&mut node,&format!("{grid}/Card1"));
        assert_eq!(browser.extra.cb_cat_of.as_deref(),Some("new"));
        browser.extra.cb_cat_of=None;
        // Library: the installed ones only; search narrows the list.
        click(&mut browser,&mut node,&format!("{cb}/TopTabs/LibraryTab"));
        assert_eq!(name(&node,0).as_deref(),Some("Have"));assert!(name(&node,1).is_none());
        click(&mut browser,&mut node,&format!("{cb}/TopTabs/ContentBrowserTab"));
        browser.extra.cb_query="new".into();browser.refresh_browser(&mut node);
        assert_eq!(name(&node,0).as_deref(),Some("New One"));assert!(name(&node,1).is_none());
        // Back on Mods: the community list again.
        click(&mut browser,&mut node,&format!("{vl}/FiltersBar/FiltersLayout/ModsTog"));
        assert!(!browser.extra.cb_ody);
        let _=std::fs::remove_dir_all(&base);
    }
    #[test]
    fn community_downloads_list_and_are_removed_with_their_import(){
        let base=std::env::temp_dir().join(format!("rusttd6-community-tab-{}",std::process::id()));
        let _=std::fs::remove_dir_all(&base);
        let root=base.join("local_extracted");std::fs::create_dir_all(&root).unwrap();
        let dir=crate::community_mods::folder(&root);std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("ABCDEFG.json"),json!({"modPackage":{"manifest":{"id":"fast-darts","name":"Fast Darts","version":"3","gameVersion":"58.0","description":"Darts fly faster."}}}).to_string()).unwrap();
        // What the import made of it (official_mods.py): mods/btd6-fast-darts, switched on.
        let made=modding::directory(&root).join("btd6-fast-darts");std::fs::create_dir_all(&made).unwrap();
        std::fs::write(made.join(".btd6_official.json"),json!({"source":dir.join("ABCDEFG.json").to_string_lossy()}).to_string()).unwrap();
        let (mut browser,mut node)=fixture(vec![entry("btd6-fast-darts")],HashSet::from(["btd6-fast-darts".to_owned()]));
        browser.root=root.clone();browser.rebuild(&mut node);
        // The download's import is in the Mod Manager.
        assert_eq!(browser.rows[0].community.as_deref(),Some("ABCDEFG"));
        // Remove (a mod's gear in the Mod Manager): the download, the imported mod, and its place in
        // the enabled list.
        browser.focus=Some(0);browser.details(&mut node);
        let path=format!("{DETAILS}/Header/RemoveCommunity");
        node.find_mut(&path).unwrap().screen=Rect::new(10.0,10.0,40.0,40.0);
        assert!(browser.click_details(&mut node,vec2(20.0,20.0)));
        assert!(!dir.join("ABCDEFG.json").exists());assert!(!made.exists());
        assert_eq!(browser.pending.take().unwrap(),Vec::<String>::new());
        // (Its catalogue entry stays until Reload: the test's catalogue is fixed.)
        assert!(browser.rows.iter().all(|c|c.community.is_none()));
        let _=std::fs::remove_dir_all(&base);
    }
    #[test]
    fn selecting_a_mod_is_separate_from_enabling_it_and_conflicts_are_visible(){
        let (mut browser,mut node)=fixture(vec![entry("a"),entry("b")],HashSet::new());
        click(&mut browser,&mut node,&format!("{LIST}/Mod1"));
        assert_eq!(browser.focus,Some(1));assert!(std::mem::take(&mut browser.reset_details));assert!(browser.pending.is_none());assert!(browser.selected.is_empty());
        click(&mut browser,&mut node,&format!("{LIST}/Mod1/Toggle"));
        assert_eq!(browser.pending.take().unwrap(),vec!["b"]);
        click(&mut browser,&mut node,&format!("{LIST}/Mod0"));
        click(&mut browser,&mut node,&format!("{LIST}/Mod0/Toggle"));
        assert_eq!(browser.pending.take().unwrap(),vec!["a","b"]);
        assert!(node.find(&format!("{FOOTER}/Status")).unwrap().txt.as_ref().unwrap().text.contains("More than one"));
        click(&mut browser,&mut node,&format!("{LIST}/Mod0/Toggle"));
        assert_eq!(browser.pending.take().unwrap(),vec!["b"]);
        assert!(!node.find(&format!("{FOOTER}/Status")).unwrap().txt.as_ref().unwrap().text.contains("More than one"));
    }
    #[test]
    fn row_switch_is_instant_and_does_not_change_the_inspected_mod(){
        let (mut browser,mut node)=fixture(vec![entry("a"),entry("b")],HashSet::new());
        assert_eq!(browser.focus,Some(0));
        assert!(node.find(&format!("{DETAILS}/Status")).is_none());
        assert!(!node.find(FOOTER).unwrap().active);
        click(&mut browser,&mut node,&format!("{LIST}/Mod1/Toggle"));
        assert_eq!(browser.pending.take().unwrap(),vec!["b"]);assert_eq!(browser.focus,Some(0));
        assert!(node.find(&format!("{DETAILS}/Status")).is_none());
        assert!(!node.find(FOOTER).unwrap().active);
        click(&mut browser,&mut node,&format!("{LIST}/Mod1/Toggle"));
        assert!(browser.pending.take().unwrap().is_empty());assert_eq!(browser.focus,Some(0));
    }
    #[test]
    fn missing_enabled_mod_can_be_removed_and_invalid_mod_cannot_be_enabled(){
        let (mut browser,mut node)=fixture(vec![],HashSet::from(["gone".into()]));
        assert!(browser.rows[0].missing);
        click(&mut browser,&mut node,&format!("{LIST}/Mod0/Toggle"));
        assert!(browser.pending.take().unwrap().is_empty());assert!(browser.rows.is_empty());
        let (mut browser,mut node)=fixture(vec![Entry{folder:"broken".into(),manifest:Err("Invalid JSON".into())}],HashSet::new());
        click(&mut browser,&mut node,&format!("{LIST}/Mod0/Toggle"));
        assert!(browser.pending.is_none()&&browser.selected.is_empty());
    }
    #[test]
    fn mod_settings_buttons_update_preview_and_emit_persistence_without_enabling(){
        let manifest=Manifest::parse(include_bytes!("../../mods/practice-start/mod.json")).unwrap();
        let (mut browser,mut node)=fixture(vec![Entry{folder:"practice".into(),manifest:Ok(manifest.clone())}],HashSet::new());
        click(&mut browser,&mut node,&format!("{DETAILS}/starting_cash/Plus"));
        assert!(browser.pending.is_none());assert!(browser.selected.is_empty());
        let saved=browser.pending_settings.take().unwrap();
        assert_eq!(saved["practice-start"]["starting_cash"].as_f64(),Some(110000.0));
        assert_eq!(browser.rows[0].rules,manifest.resolved(&saved).unwrap());
        assert!(node.find(&format!("{DETAILS}/starting_cash/Input/Text")).unwrap().txt.as_ref().unwrap().text.contains("110,000"));
        click(&mut browser,&mut node,&format!("{DETAILS}/starting_lives/Minus"));
        assert_eq!(browser.pending_settings.take().unwrap()["practice-start"]["starting_lives"].as_f64(),Some(199.0));
        click(&mut browser,&mut node,&format!("{DETAILS}/Header/ResetSettings"));
        assert!(browser.pending_settings.take().unwrap().is_empty());
        assert_eq!(browser.rows[0].rules,manifest.on_new_sandbox);
    }
    #[test]
    fn a_mods_own_settings_get_controls_that_save_and_reset(){
        let manifest=Manifest::parse(include_bytes!("../../mods/ultimate-crosspathing/mod.json")).unwrap();
        let (mut browser,mut node)=fixture(vec![Entry{folder:"ultimate-crosspathing".into(),manifest:Ok(manifest.clone())}],HashSet::new());
        let text=|node:&Node,path:&str|node.find(path).unwrap().txt.as_ref().unwrap().text.clone();
        assert!(text(&node,&format!("{DETAILS}/max_tiers/Value")).contains("Max Tiers"));
        assert_eq!(text(&node,&format!("{DETAILS}/max_tiers/Input/Text")),"15");
        click(&mut browser,&mut node,&format!("{DETAILS}/max_tiers/Plus"));
        assert!(browser.pending_settings.is_none(),"15 is the highest");
        click(&mut browser,&mut node,&format!("{DETAILS}/max_tiers/Minus"));
        let saved=browser.pending_settings.take().unwrap();
        assert_eq!(saved["ultimate-crosspathing"],json!({"max_tiers":14.0,"scrap_mode":0.0}));
        click(&mut browser,&mut node,&format!("{DETAILS}/scrap_mode/Plus"));
        let saved=browser.pending_settings.take().unwrap();
        assert_eq!(saved["ultimate-crosspathing"]["scrap_mode"],json!(1.0));
        assert_eq!(manifest.resolved(&saved).unwrap().values["max_tiers"],14.0);
        // Typed: checked against the setting's range.
        browser.begin_edit(&mut node,"max_tiers");browser.edit_text(&mut node,"3",false,false);
        assert!(!browser.commit_edit(&mut node));assert!(browser.notice.as_ref().unwrap().contains("from 7 to 15"));
        browser.edit_text(&mut node,"9",false,true);assert!(browser.commit_edit(&mut node));
        assert_eq!(browser.pending_settings.take().unwrap()["ultimate-crosspathing"]["max_tiers"],json!(9.0));
        click(&mut browser,&mut node,&format!("{DETAILS}/Header/ResetSettings"));
        assert!(browser.pending_settings.take().unwrap().is_empty());
        assert_eq!(browser.rows[0].rules.values["max_tiers"],15.0);
        assert_eq!(browser.rows[0].rules.values["scrap_mode"],0.0);
        assert!(browser.selected.is_empty(),"changing settings doesn't enable the mod");
    }
    #[test]
    fn mod_settings_can_recover_after_author_removes_controls(){
        let (mut browser,mut node)=fixture(vec![entry("a")],HashSet::from(["a".into()]));
        browser.overrides.insert("a".into(),json!({"starting_cash":200000}));browser.rebuild(&mut node);
        assert!(node.find(&format!("{DETAILS}/SettingsError")).is_some());
        click(&mut browser,&mut node,&format!("{DETAILS}/Header/ResetSettings"));
        assert!(browser.overrides.is_empty());
        assert!(browser.catalog.compile_with(&browser.selected,&browser.overrides).is_ok());
    }


    use crate::welcome_popup::{inside,local_rect,overlaps};
    /// `n`'s rect in its parent's, offset into the parent's own frame.
    fn within(n:&Node,parent:Rect)->Rect{let r=local_rect(n,parent.size());Rect::new(parent.x+r.x,parent.y+r.y,r.w,r.h)}
    fn apart(rects:&[(&str,Rect)]){
        for (i,(a,ra)) in rects.iter().enumerate(){for (b,rb) in &rects[i+1..]{assert!(!overlaps(*ra,*rb),"{a} overlaps {b}: {ra:?} {rb:?}");}}
    }
    fn long_mod()->(Browser,Node){
        let manifest=Manifest::parse(include_bytes!("../../mods/ultimate-crosspathing/mod.json")).unwrap();
        fixture(vec![Entry{folder:"ultimate-crosspathing".into(),manifest:Ok(manifest)},entry("beta")],HashSet::new())
    }
    #[test]
    fn details_blocks_header_and_number_rows_fit(){
        let (_,node)=long_mod();
        let details=node.find(DETAILS).unwrap();
        assert!(details.children.iter().all(|c|c.rt.size.x<=DW+0.01),"blocks fit the details");
        assert!(node.find(&format!("{DETAILS}/SwitchesTitle")).is_none(),"no utility switches");
        // The header's name / line / icon don't overlap, nor does the Reset button.
        let (_,node)=fixture(vec![Entry{folder:"p".into(),manifest:Manifest::parse(include_bytes!("../../mods/practice-start/mod.json"))}],HashSet::new());
        let header=node.find(&format!("{DETAILS}/Header")).unwrap();
        let r=Rect::new(0.0,0.0,header.rt.size.x,header.rt.size.y);
        let parts:Vec<(&str,Rect)>=["Name","Version","ResetSettings"].into_iter().map(|p|(p,within(header.find(p).unwrap(),r))).collect();
        for (p,pr) in &parts{assert!(inside(*pr,r),"{p}");}
        apart(&parts);
        // Number rows: label, field, - and + side by side inside the row.
        let row=node.find(&format!("{DETAILS}/starting_cash")).unwrap();
        let r=Rect::new(0.0,0.0,row.rt.size.x,row.rt.size.y);
        let parts:Vec<(&str,Rect)>=["Value","Input","Minus","Plus"].into_iter().map(|p|(p,within(row.find(p).unwrap(),r))).collect();
        for (p,pr) in &parts{assert!(inside(*pr,r),"{p} {pr:?}");}
        apart(&parts);
    }
    #[test]
    fn long_descriptions_get_room_and_the_gallery_uses_btd6_arrows_and_pips(){
        assert_eq!(wrapped_lines("one two three",7),2);assert_eq!(wrapped_lines("a\nb",80),2);
        let (mut browser,mut node)=long_mod();
        let desc=node.find(&format!("{DETAILS}/Description")).unwrap();
        let text=&desc.txt.as_ref().unwrap().text;
        // At least as many lines as the text needs at half a size per character.
        let lines=(text.chars().count() as f32*26.0/DW).ceil();
        assert!(desc.rt.size.y>=lines*52.0*1.3,"{} for {lines} lines",desc.rt.size.y);
        browser.rows[0].gallery=vec![PathBuf::from("a.png"),PathBuf::from("b.png"),PathBuf::from("c.png")];
        browser.details(&mut node);
        let g=format!("{DETAILS}/Gallery");
        assert!(node.find(&format!("{g}/GalleryNext/Image")).unwrap().img.as_ref().unwrap().sprite.as_deref()==Some("NextArrowSmallYellow"));
        for step in 0..4{
            let at=step%3;
            for i in 0..3{assert_eq!(node.find(&format!("{g}/GalleryPips/Pip{i}/On")).unwrap().active,i==at,"step {step}");}
            click(&mut browser,&mut node,&format!("{g}/GalleryNext"));
        }
        click(&mut browser,&mut node,&format!("{g}/GalleryPips/Pip2"));assert_eq!(browser.extra.gallery_at,2);
        click(&mut browser,&mut node,&format!("{g}/GalleryPrev"));assert_eq!(browser.extra.gallery_at,1);
    }
    #[test]
    fn the_panel_fills_the_canvas_below_the_back_button(){
        for canvas in [vec2(4622.0,2600.0),vec2(4160.0,2600.0),vec2(3840.0,2880.0),vec2(6000.0,2600.0)]{
            let k=fit_scale(canvas);
            let (w,h)=(PANEL.x*k,PANEL.y*k);
            let top=canvas.y*0.5-(TOP_RESERVE-EDGE)*0.5+h*0.5;
            assert!(w<=canvas.x-2.0*EDGE+0.5&&top<=canvas.y-TOP_RESERVE+0.5&&top-h>=EDGE-0.5,"{canvas}");
            // One of the two limits is reached: no more room is left unused.
            assert!((w-(canvas.x-2.0*EDGE)).abs()<1.0||(h-(canvas.y-TOP_RESERVE-EDGE)).abs()<1.0,"{canvas}");
        }
        assert!(fit_scale(vec2(4622.0,2600.0))>1.0,"a 16:9 window shows it larger than the prefab's 3660 x 1904 panel");
    }


    /// Map codes the Maps tab plays: letters and digits only.
    #[test]
    fn map_codes_are_checked(){
        assert!(crate::community_index::Kind::Maps.valid_id("ZMYWROV")&&!crate::community_index::Kind::Maps.valid_id("a/b"));
    }
    #[test]
    fn creator_hub_more_pages_and_wraps_and_mod_page_backdrop_dismisses(){
        let base=std::env::temp_dir().join(format!("rusttd6-hub-page-{}",std::process::id()));
        let _=std::fs::remove_dir_all(&base);
        let root=base.join("local_extracted");
        std::fs::create_dir_all(root.join("ui/prefabs")).unwrap();
        for i in 0..8usize{
            let mut d=crate::mod_package::Draft::new(&format!("Draft {i:02}"));
            d.id=format!("{i:032}");
            d.save(&root).unwrap();
        }
        fn n(name:&str,children:Vec<serde_json::Value>)->serde_json::Value{json!({"name":name,"active":true,"children":children})}
        fn t(name:&str)->serde_json::Value{json!({"name":name,"active":true,"comps":[{"type":"TextMeshProUGUI","enabled":true,"m_text":"","m_fontSize":48}]})}
        let rail=n("Rail",(0..4).map(|i|n(&format!("R{i}"),vec![n("BgSelected",vec![]),n("Content",vec![n("TextCol",vec![n("Row",vec![n("CountPill",vec![t("Text")])]),t("LastEdited")])])])).collect());
        let cont=n("ContinueCard",vec![n("TextCol",vec![t("Header"),t("Name"),n("MetaRow",vec![t("Meta")])])]);
        let cell=n("CreatorHubDraftCell",vec![n("Row",vec![t("Name"),t("When")])]);
        let grid=n("DraftGrid",vec![n("NewCellBtn",vec![]),cell,n("MoreCell",vec![t("Count")])]);
        let hub=n("CreatorHubUI",vec![n("Canvas",vec![n("CreatorHub",vec![n("Content",vec![n("Panel",vec![n("HubRoot",vec![rail,n("Detail",vec![n("Content",vec![cont,grid])])])])])])])]);
        std::fs::write(root.join("ui/prefabs/CreatorHubUI.json"),hub.to_string()).unwrap();

        let vl=n("VerticalLayout",vec![n("SearchBar",vec![n("SearchPanel",vec![n("SearchField",vec![n("Text Area",vec![n("SearchPlaceholder",vec![]),n("SearchText",vec![])])])])]),
            n("FiltersBar",vec![n("FiltersLayout",vec![n("ModsTog",vec![n("Bg",vec![]),n("BgSelected",vec![])])])]),
            n("ScrollArea",vec![n("FoundNothingTxt",vec![]),n("SearchingImg",vec![]),n("Viewport",vec![n("GridLayoutGroup",vec![])])])]);
        let mp=n(MOD_PAGE,vec![n("Panel",vec![n("Background",vec![n("TopInfo",vec![n("ModNameInput",vec![n("Text Area",vec![t("Text")])])])]),
            n("Content",vec![n("ModImage",vec![n("Thumbnail",vec![n("Icon",vec![])])]),n("DescriptionColumn",vec![n("ModDescription",vec![n("DescriptionInput",vec![n("Text Area",vec![t("Text")])])])]),
                n("PlayModeStuff",vec![n("PlayerContentInfo",vec![n("AuthorGroup",vec![n("NameStarGroup",vec![t("AuthorNameTxt")])]),t("VersionTxt"),n("LikeGroup",vec![t("RatingTxt")]),n("CodeAndCopy",vec![n("Code",vec![t("Text")]),n("SocialShareBtn",vec![])])])]),
                n("ModContent",vec![n("ModContentPreview",vec![n("ContentLayout",vec![n("Template",vec![])])])]),
                n("ButtonGroup",vec![n("AddBtn",vec![n("UpdateSpinner",vec![])]),n("RemoveBtn",vec![])])])])]);
        let scene=n("ContentBrowserUI",vec![n("Canvas",vec![n("ContentBrowser",vec![n("Container",vec![
            n("TopTabs",vec![n("ContentBrowserTab",vec![n("Bg",vec![]),n("BgSelected",vec![])]),n("LibraryTab",vec![n("Bg",vec![]),n("BgSelected",vec![])])]),
            n("CenterGroup",vec![vl]),n("FlavorDropdown",vec![t("Text")]),n("RefreshBtn",vec![]),
            n("Pagination",vec![n("PreviousPageBtn",vec![]),t("PageTxt"),n("NextPageBtn",vec![])]),n("ButtonsGroup",vec![n("CreateBtn",vec![])])])])])]);
        let card=n("ModTemplate",vec![n("Background",vec![t("ChalNameTxt")])]);
        std::fs::write(root.join("ui/prefabs/ContentBrowserUI.json"),scene.to_string()).unwrap();
        std::fs::write(root.join("ui/prefabs/ContentBrowserModPanel.json"),card.to_string()).unwrap();

        let (mut browser,mut node)=fixture(Vec::new(),HashSet::new());
        browser.root=root.clone();
        browser.graft_hub(&mut node);
        assert!(browser.graft_browser(&mut node));
        browser.show_hub(&mut node);
        let grid_path=format!("{BASE}/{HUB}/Content/Panel/HubRoot/Detail/Content/DraftGrid");
        assert!(node.find(&format!("{grid_path}/MoreCell")).unwrap().active);
        assert_eq!(node.find(&format!("{grid_path}/MoreCell/Count")).unwrap().txt.as_ref().unwrap().text,"+2 more");
        click(&mut browser,&mut node,&format!("{grid_path}/MoreCell"));
        assert_eq!(browser.extra.hub_at,6);
        assert!(node.find(&format!("{grid_path}/MoreCell")).unwrap().active);
        assert_eq!(node.find(&format!("{grid_path}/MoreCell/Count")).unwrap().txt.as_ref().unwrap().text,"First page");
        click(&mut browser,&mut node,&format!("{grid_path}/MoreCell"));
        assert_eq!(browser.extra.hub_at,0);
        assert!(browser.dismiss(&mut node));

        // ModPage: bad share link surfaces notice; Container/Notice shows when cards are present; backdrop click closes ModPage.
        node.find_mut(&format!("{BASE}/ContentBrowser")).unwrap().children.push(Node::from_json(&mp));
        browser.extra.mod_page=true;
        browser.extra.listing_file=true;
        browser.extra.listing=Some(Ok(crate::community_mods::parse_listing(br#"{"community_version":1,"mods":[{"id":"ABCDEFG","name":"Alpha"}]}"#).unwrap()));
        browser.show_browser(&mut node);
        browser.browser_text(&mut node,"https://join.btd6.com/Map/ZMYWROV",false,true);
        assert!(node.find(&format!("{BASE}/ContentBrowser/Container/CenterGroup/VerticalLayout/ScrollArea/FoundNothingTxt")).unwrap().active);
        browser.extra.cb_query.clear();
        browser.refresh_browser(&mut node);
        assert!(node.find(&format!("{BASE}/ContentBrowser/Container/Notice")).is_some());
        browser.extra.cb_page_of=Some("ABCDEFG".into());
        browser.refresh_browser(&mut node);
        assert!(node.find(&format!("{BASE}/ContentBrowser/{MOD_PAGE}/Panel/Notice")).is_some());
        node.find_mut(&format!("{BASE}/ContentBrowser/{MOD_PAGE}/Panel/Background")).unwrap().screen=Rect::new(100.0,100.0,400.0,400.0);
        assert!(browser.click(&mut node,vec2(10.0,10.0)));
        assert!(browser.extra.cb_page_of.is_none());

        // An added mod's page says what the import left out.
        assert_eq!(super::partly("Works only partly in RustTD6. Without effect: Range Mod: additive. Made with BTD6's Mod Editor; imported by RustTD6. Fun"),
            Some("Works only partly in RustTD6. Without effect: Range Mod: additive."));
        assert_eq!(super::partly("Made with BTD6's Mod Editor; imported by RustTD6."),None);

        // ContentBrowser grid cards clip clicks to ScrollArea/Viewport.
        let vp_path=format!("{BASE}/ContentBrowser/Container/CenterGroup/VerticalLayout/ScrollArea/Viewport");
        let card_path=format!("{vp_path}/GridLayoutGroup/Card0");
        browser.refresh_browser(&mut node);
        node.find_mut(&vp_path).unwrap().screen=Rect::new(0.0,200.0,800.0,400.0);
        node.find_mut(&card_path).unwrap().screen=Rect::new(20.0,20.0,100.0,100.0);
        assert!(!browser.click(&mut node,vec2(40.0,40.0)));
        assert!(browser.extra.cb_page_of.is_none());
        node.find_mut(&card_path).unwrap().screen=Rect::new(20.0,220.0,100.0,100.0);
        assert!(browser.click(&mut node,vec2(40.0,240.0)));
        assert_eq!(browser.extra.cb_page_of.as_deref(),Some("ABCDEFG"));
        let _=std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_damaged_mod_order_file_falls_back_to_the_default_order_and_is_kept_aside() {
        for damage in crate::save_file::tests::DAMAGE {
            let base = crate::save_file::tests::folder("mod-order");
            let root = base.join("data");
            let file = modding::directory(&root).join(ORDER_FILE);
            crate::save_file::write_json(&file, &["b", "a"]).unwrap();
            assert_eq!(read_order(&root), vec!["b".to_owned(), "a".to_owned()]);
            std::fs::write(&file, damage).unwrap();
            assert!(read_order(&root).is_empty());
            assert_eq!(std::fs::read(crate::save_file::damaged_copy(&file)).unwrap(), damage);
            std::fs::remove_dir_all(base).unwrap();
        }
    }
}
