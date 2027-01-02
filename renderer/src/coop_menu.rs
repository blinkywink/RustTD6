//! Private peer lobby controls using the original lobby scene.
use crate::uitree::Node;
use macroquad::prelude::*;
pub(super) const BASE:&str="Canvas/CoopLobbyScreen";
const PANEL:&str="Canvas/CoopLobbyScreen/BgPanel";
const SETTINGS:&str="Canvas/CoopLobbyScreen/BgPanel/StandardMatchUI";
/// The game type banner under the map's name: not a list here (the game's isn't with one valid
/// type); it says whether the match has Custom rules or mods (`match_label`).
const GAME_TYPE:&str="Canvas/CoopLobbyScreen/BgPanel/CoopGameTypeBg";
/// The Mods button (the boss button's place; no bosses here): the Custom rules editor, with the
/// match's mods at its bottom.
const MODS_BUTTON:&str="Canvas/CoopLobbyScreen/BgPanel/TopRightButtonGroup/BossSelectButton";
const DROPS:[&str;4]=["DiffDropdown","GameModeDropdown","PowersDropdown","KnowledgeDropdown"];
/// Each row's label (DROPS order).
const LABELS:[&str;4]=["DiffLbl","GameModeLbl","PowersLbl","KnowledgeLbl"];
/// The game type banner's text: Standard, Custom Rules (the host set rules in the editor) or the
/// boss of the rules, and the match's mods when it has any.
fn match_label(rules:Option<&rrbtd6_coop::Challenge>,mods:usize)->String{
    let kind=match rules{
        Some(rrbtd6_coop::Challenge{boss:Some(b),..})=>{
            let name=crate::uitree::game_text(&b.family).unwrap_or_else(||crate::spaced(&b.family));
            if b.elite{format!("{name} - {}",crate::uitree::game_text("Elite").unwrap_or_else(||"Elite".to_owned()))}else{name}
        }
        Some(_)=>crate::lang::ours("Custom Rules"),None=>"Standard".to_owned()};
    match mods{0=>kind,1=>crate::lang::ours_fmt("{0} + 1 Mod",&[&kind]),n=>crate::lang::ours_fmt("{0} + {1} Mods",&[&kind,&n])}
}
/// The Monkey Knowledge dropdown (not in BTD6): rrbtd6_coop::KNOWLEDGE_* order.
const KNOWLEDGE:[&str;2]=["All Knowledge","No Knowledge"];
/// The Powers dropdown (not in BTD6; DEVIATIONS.md): each choice's rule and text, a new room's first.
const POWERS:[(u8,&str);4]=[(rrbtd6_coop::POWERS_UTILITY,"Simple"),(rrbtd6_coop::POWERS_ON,"All Powers"),
    (rrbtd6_coop::POWERS_INSTAS,"Powers + Insta Monkeys"),(rrbtd6_coop::POWERS_OFF,"None")];
/// The four settings rows (not BTD6's two, 166 apart from -286.75; DEVIATIONS.md): the first
/// row's y below the panel top and the step, so all four fit above the code / rewards strip.
const ROW_TOP:f32=-262.0;
const ROW:f32=140.0;
/// The panel grows this much at the bottom for the four rows; the lobby code and rewards (and
/// their insert) move down by STRIP, the player slots by GROW.
const GROW:f32=210.0;
const STRIP:f32=225.0;
/// English.xml WaitingForPlayer.
/// How far above the loading wheel's text the relay line is drawn (canvas units).
const RELAY_LINE_UP:f32=2250.0;
/// Whether the lobby's status line is drawn above the banner: the relay line, and any line while the Ready button
/// covers the loading wheel's place (`ready_there`: the host's, not once the match counts down).
fn line_goes_up(relay_line:bool,ready_there:bool,starting:bool)->bool{relay_line||ready_there&&!starting}
const WAITING_FOR_PLAYER:&str="Waiting for player...";
const DIVISIONS:[&str;7]=["Horizontal","Vertical","DiagonalLR","DiagonalRL","FreeForAll","RadioActive","Stairs"];
const DIFFICULTIES:[&str;3]=["Easy","Medium","Hard"];
/// The mode dropdown's labels (CoopLobbyScreen.SetDifficulty: English.xml "Mode <id>").
const MODES:[&[&str];3]=[
    &["Standard","Primary Only","Deflation"],
    &["Standard","Military Only","Apopalypse","Reverse"],
    &["Standard","Magic Monkeys Only","Double HP MOABs","Half Cash","Alternate Bloons Rounds","Impoppable","CHIMPS"],
];
/// game.json's mode name for the lobby's difficulty and mode (as frontend.rs MODE_BUTTONS).
pub(crate) fn mode_name(difficulty:u8,mode:u8)->Option<String>{
    const NAMES:[&[&str];3]=[
        &["Easy","Easy PrimaryOnly","Easy Deflation"],
        &["Medium","Medium MilitaryOnly","Medium Apopalypse","Medium Reverse"],
        &["Hard","Hard MagicOnly","Hard DoubleMoabHealth","Hard HalfCash","Hard AlternateBloonsRounds","Impoppable","CHIMPS"],
    ];
    NAMES.get(difficulty as usize)?.get(mode as usize).map(|s|s.to_string())
}
/// The lobby's difficulty and mode for a game.json mode name (mode_name's inverse).
pub(crate) fn mode_index(name:&str)->Option<(u8,u8)>{
    (0..3u8).flat_map(|d|(0..8u8).map(move|m|(d,m))).find(|&(d,m)|mode_name(d,m).as_deref()==Some(name))
}
/// game/coop_areas.json's name for the lobby's division.
pub(crate) fn division_name(division:u8)->Option<&'static str>{DIVISIONS.get(division as usize).copied()}
const FREE_FOR_ALL:usize=4;
pub(super) struct Lobby {custom_modes:Vec<String>,difficulty:usize,mode:usize,powers:usize,knowledge:usize,
    /// The host's Custom rules (None: Standard; the editor's defaults are Standard).
    pub(super) challenge:Option<rrbtd6_coop::Challenge>,
    /// The match's mods (IDs): the room's, or the host's just picked while the room takes them.
    pub(super) mods:Vec<String>,
    /// Mods pressed: the rules editor to show, Some(view only) (frontend opens it).
    pub(super) edit_request:Option<bool>,
    open:Option<usize>,closed:[bool;4],division:usize,
    /// The map `division` was picked on.
    map:String,editable:bool,pub(super) changed:bool,net_revision:u64,network_room:Option<rrbtd6_coop::Room>,
    /// The room refused this player for a different version: the status panel restarts RustTD6
    /// through its launcher, which installs the update.
    update_offer:bool,
    /// Where the loading wheel's text sits (the relay line is moved from there).
    text_y:Option<f32>,
    loc:std::collections::HashMap<String,String>,
    /// The dropdowns' template heights as the prefab has them (each list shrinks from it).
    template_h:[Option<f32>;4]}
/// The dropdown's node (DROPS index).
fn drop_path(which:usize)->String{format!("{SETTINGS}/{}",DROPS[which])}
/// Autotest only: an env hook's value.
fn autotest_env(name:&str)->Option<String>{std::env::var_os("RRBTD6_AUTOTEST").and(std::env::var(name).ok())}
/// RRBTD6_COOP_PREVIEW=1 (autotest): the lobby as a host sees it, with a lobby code and rewards,
/// without a room (layout screenshots).
pub(crate) fn preview()->bool{autotest_env("RRBTD6_COOP_PREVIEW").is_some()}
/// A co-op refusal for a different RustTD6 / BTD6 version (coop transport's Hello check).
fn version_mismatch(status:&str)->bool{status.contains(rrbtd6_coop::identity::UPDATE_HINT)}
/// Start the launcher (it checks for and installs updates, then starts the game again) and quit.
fn update_through_launcher(){
    let Some(dir)=std::env::current_exe().ok().and_then(|p|p.parent().map(std::path::Path::to_path_buf)) else{return};
    for name in ["rrbtd6-launcher.exe","rrbtd6-launcher","RustTD6"]{
        let launcher=dir.join(name);
        if launcher.is_file()&&std::process::Command::new(&launcher).current_dir(&dir).spawn().is_ok(){eprintln!("exit: the launcher updates the game");crate::save_threads::finish();std::process::exit(0);}
    }
}
impl Lobby{
    pub fn new(node:&mut Node)->Self{
        node.hide_named(&["LoadingObject","DebugStartGame","DebugReadyPanel","CoopLobbyReconnectingPanel","BossSelectPanel","BossChallengeMapSelect","Jewel","HeroIconChangeFx","CopyCodeTick","GoldenBloon","MonkeyTeams","CollectionEventIcon","ChimpsGlintsFxGold","ChimpsSparklesFxHematite"]);
        for path in ["BgPanel/BossMatchUI","BgPanel/Code","SelectionButton/PublicButton","Hotkeys","BgPanel/TopRightButtonGroup/ChallengeRules","BgPanel/MapGroup/MapInfoPane/BronzeBg","BgPanel/MapGroup/MapInfoPane/SilverBg"]{node.set_active(&format!("{BASE}/{path}"),false);}
        node.set_active(&format!("{BASE}/BgPanel/StandardMatchUI"),true);
        // The game type dropdown: Standard only (no boss or ranked games here), so not interactable
        // (UpdateButtonStates: two or more valid types); its caption GetCoopGameTypeLocKey's.
        node.set_text(&format!("{BASE}/BgPanel/CoopGameTypeBg/Text"),"Standard");
        node.set_interactable(&format!("{BASE}/BgPanel/CoopGameTypeBg/CoopGameTypeDropdown"),false);
        node.set_text(&format!("{BASE}/SelectionButton/ReadyButton/ConfirmText"),&crate::lang::ours("Not connected"));
        if let Some(banner)=node.find_mut(&format!("{SETTINGS}/Banner")){banner.rt.size.x=2950.0;}
        Self::layout(node);
        let mut lobby=Self{custom_modes:Vec::new(),difficulty:1,mode:0,powers:0,knowledge:0,challenge:None,mods:Vec::new(),edit_request:None,open:None,closed:[false;4],division:FREE_FOR_ALL,map:String::new(),editable:true,changed:false,net_revision:u64::MAX,network_room:None,update_offer:false,text_y:None,loc:Default::default(),template_h:[None;4]};
        lobby.open=std::env::var("RRBTD6_COOP_DROPDOWN").ok().and_then(|s|s.parse::<usize>().ok()).filter(|&i|i<DROPS.len());
        // Autotest: RRBTD6_COOP_CUSTOM starts with Custom rules (autotest_challenge);
        // RRBTD6_COOP_MODS=id,id with those mods; RRBTD6_CHALLENGE_EDITOR=1 opens the rules editor
        // (screenshots).
        if let Some(rules)=autotest_challenge(){lobby.challenge=Some(rules);}
        if let Some((d,m))=autotest_mode(){(lobby.difficulty,lobby.mode)=(d as usize,m as usize);}
        if let Some(ids)=autotest_env("RRBTD6_COOP_MODS"){lobby.mods=ids.split(',').filter(|s|!s.is_empty()).map(str::to_owned).collect();}
        // RRBTD6_COOP_POWERS=n: the Powers row's nth choice.
        if let Some(p)=autotest_powers(){lobby.powers=p;}
        if autotest_env("RRBTD6_CHALLENGE_EDITOR").is_some(){lobby.edit_request=Some(false);}
        lobby.refresh(node);lobby
    }
    /// The settings rows: BTD6's Difficulty and Game Mode plus Powers and Knowledge (cloned from
    /// Game Mode's), four evenly spaced rows; the panel grows at the bottom for them, with the
    /// lobby code and rewards below the rows and the player slots below the panel.
    fn layout(node:&mut Node){
        if let Some(panel)=node.find_mut(SETTINGS){
            for (from,to) in [("GameModeLbl","PowersLbl"),("GameModeDropdown","PowersDropdown"),("GameModeLbl","KnowledgeLbl"),("GameModeDropdown","KnowledgeDropdown")]{
                if panel.children.iter().any(|n|n.name==to){continue;}
                let Some(mut row)=panel.children.iter().find(|n|n.name==from).cloned() else{continue};
                row.name=to.into();panel.children.push(row);
            }
            for (i,(label,drop)) in LABELS.iter().zip(DROPS).enumerate(){
                for name in [*label,drop]{
                    if let Some(n)=panel.children.iter_mut().find(|n|n.name==name){n.rt.pos.y=ROW_TOP-ROW*i as f32;}
                }
            }
            if let Some(n)=panel.children.iter_mut().find(|n|n.name=="Bg"){n.rt.size.y+=GROW;n.rt.pos.y-=GROW*0.5;}
            for name in ["InsertBg","Rewards"]{
                if let Some(n)=panel.children.iter_mut().find(|n|n.name==name){n.rt.pos.y-=STRIP;}
            }
        }
        if let Some(n)=node.find_mut(&format!("{PANEL}/Code")){n.rt.pos.y-=STRIP;}
        // (LobbyPanelOpen2 animates the slots' anchored y: they move down by their layout's top
        // padding, in its 0.9 scale.)
        if let Some(n)=node.find_mut(&format!("{BASE}/CoopPlayerInfo"))
            && let Some(crate::uitree::Layout::Line{pad,..})=&mut n.layout{pad[2]+=GROW/0.9;}
        // The code clears the eye toggle at its left.
        if let Some(n)=node.find_mut(&format!("{PANEL}/Code/Insert/CodeInfo")){n.rt.pos.x+=72.0;n.rt.size.x-=144.0;}
        node.set_text(&format!("{SETTINGS}/PowersLbl"), &crate::lang::ours("Powers:"));
        node.set_text(&format!("{SETTINGS}/KnowledgeLbl"), &crate::lang::ours("Monkey Knowledge:"));
        // The settings panel's background, banner and code insert are drawn first (they were
        // StandardMatchUI's: the same rects, as it stretches over BgPanel), so the rows' lists
        // (StandardMatchUI, drawn after the map, code and buttons) open over everything.
        if let Some(bg)=node.find_mut(PANEL){
            let mut moved=Vec::new();
            if let Some(settings)=bg.children.iter_mut().find(|n|n.name=="StandardMatchUI"){
                for name in ["Bg","Banner","InsertBg"]{
                    if let Some(i)=settings.children.iter().position(|n|n.name==name){let mut n=settings.children.remove(i);n.name=format!("Settings{name}");moved.push(n);}
                }
            }
            for (i,n) in moved.into_iter().enumerate(){bg.children.insert(i,n);}
            if let Some(i)=bg.children.iter().position(|n|n.name=="StandardMatchUI"){let n=bg.children.remove(i);bg.children.push(n);}
        }
    }
    fn choices(&self,which:usize)->Vec<String>{
        if which==0{DIFFICULTIES.iter().map(|s|s.to_string()).collect()}
        else if which==2{POWERS.iter().map(|p|p.1.to_string()).collect()}
        else if which==3{KNOWLEDGE.iter().map(|s|s.to_string()).collect()}
        // (A Custom match takes no mod game mode: those are Standard's.)
        else{MODES[self.difficulty].iter().map(|s|s.to_string()).chain(self.custom_modes.iter().filter(|&_|self.challenge.is_none()).cloned()).collect()}
    }
    fn refresh(&mut self,node:&mut Node){
        // The game type banner: Standard or Custom Rules, and the mods (its list isn't
        // interactable: no other game types here, as UpdateButtonStates with one valid type).
        node.set_text(&format!("{GAME_TYPE}/Text"),&match_label(self.challenge.as_ref(),self.mods.len()));
        node.set_interactable(&format!("{GAME_TYPE}/CoopGameTypeDropdown"),false);
        node.set_active(&format!("{GAME_TYPE}/CoopGameTypeDropdown/Arrow"),false);
        node.set_active(&format!("{GAME_TYPE}/CoopGameTypeDropdown/Template"),false);
        // The Mods button: the host's Custom rules and mods (the editor); everyone else reads
        // them. Changeable until the match starts.
        node.set_active(MODS_BUTTON,true);
        node.set_text(&format!("{MODS_BUTTON}/Text"),"Mods");
        // (58.0 has no GameEditorBtn; ModsIconSmall is its Mod Manager icon.)
        node.set_sprite(&format!("{MODS_BUTTON}/Image"),Some("MenuChrome/ModsIconSmall"));
        // CHIMPS never has Powers: no Powers row there.
        let chimps=self.chimps();
        node.set_active(&format!("{SETTINGS}/PowersLbl"),!chimps);
        node.set_active(&format!("{SETTINGS}/PowersDropdown"),!chimps);
        if chimps&&self.open==Some(2){self.open=None;}
        for which in 0..DROPS.len(){
            let path=drop_path(which);let choices=self.choices(which);
            let selected=[self.difficulty,self.mode,self.powers,self.knowledge][which];
            node.set_text(&format!("{path}/Text"),&crate::lang::ours(&choices[selected]));
            let content=format!("{path}/Template/Viewport/Content");
            let template=node.find(&content).and_then(|n|n.children.first()).cloned();
            if let (Some(template),Some(group))=(template,node.find_mut(&content)){
                let h=template.rt.size.y.max(1.0);group.rt.size.y=h*choices.len() as f32;
                // TMP_Dropdown.Show: a list shorter than the template shrinks to its items.
                let shown=group.rt.size.y;
                if let Some(list)=node.find_mut(&format!("{path}/Template")){
                    let full=*self.template_h[which].get_or_insert(list.rt.size.y);
                    list.rt.size.y=full-(full-shown).max(0.0);
                }
                let Some(group)=node.find_mut(&content) else{continue};
                group.children=choices.iter().enumerate().map(|(i,label)|{
                    let mut row=template.clone();row.name=format!("Option{i}");row.active=true;
                    row.rt.pos.y=-(i as f32)*h;row.set_text("Item Label",&crate::lang::ours(label));
                    row.set_active("Item Selected",i==selected);row
                }).collect();
            }
            node.set_active(&format!("{path}/Template"),self.open==Some(which));
        }
        // Unity puts an open TMP dropdown on an override-sorting canvas. Within this
        // absolute-positioned panel, drawing that dropdown last preserves the same overlap.
        if let Some(which)=self.open
            && let Some(panel)=node.find_mut(SETTINGS)
                && let Some(i)=panel.children.iter().position(|n|n.name==DROPS[which]){
                    let dropdown=panel.children.remove(i);panel.children.push(dropdown);
                }
        // The game type banner sits under the map's name (drawn after it).
        if let Some(panel)=node.find_mut(PANEL)
            && let Some(i)=panel.children.iter().position(|n|n.name=="CoopGameTypeBg"){
                let banner=panel.children.remove(i);
                let at=panel.children.iter().position(|n|n.name=="MapGroup").unwrap_or(panel.children.len());
                panel.children.insert(at,banner);
            }
        let divisions=format!("{BASE}/BgPanel/MapGroup/MapInfoPane/MapMask/CoopMapDivisions");
        for (i,name) in DIVISIONS.iter().enumerate(){
            let path=format!("{divisions}/{name}");node.set_active(&path,i==self.division);
            // (SetCoopMapDivision @0x18083b450 goes by the players in the lobby, as the match does: halves for one or two, quarters for more.)
            let two=self.network_room.as_ref().is_none_or(|r|r.players.len()<=2);
            node.set_active(&format!("{path}/2P"),two);node.set_active(&format!("{path}/4P"),!two);
        }
        for i in 0..4{
            let path=format!("{BASE}/CoopPlayerInfo/PlayerSlot{}",i+1);
            // No invented remote players or server-issued lobby code.
            node.set_active(&format!("{path}/OccupiedState"),false);
            node.set_active(&format!("{path}/EmptySlot"),!self.closed[i]);
            node.set_active(&format!("{path}/ClosedSlot"),self.closed[i]);
            // CoopPlayerPanel.SetSlotOpen: the spinner and WaitingForPlayer (a private lobby); no
            // platform friends to invite (ShowInviteButton).
            node.set_active(&format!("{path}/EmptySlot/LoadingIcon"),true);
            node.set_active(&format!("{path}/EmptySlot/InviteFriend"),false);
            node.set_text(&format!("{path}/EmptySlot/Text"),WAITING_FOR_PLAYER);
            node.set_active(&format!("{path}/EmptySlot/CloseSlotBtn"),self.editable&&self.slot_button(i));
            node.set_active(&format!("{path}/ClosedSlot/OpenSlotBtn"),self.editable&&self.slot_button(i));
        }
    }
    /// The division for `map`: the one picked while on it; another map starts without a split, bosses too (owner, 2027-01-01, DEVIATIONS
    /// "No split"; BTD6's CoopLobbyScreen.OnMapChanged @0x180d6a6d0 sets DEFAULT, which is MapDetails.coopMapDivisionType).
    fn division_on(&self,map:&str)->usize{if map==self.map{self.division}else{FREE_FOR_ALL}}
    pub fn settings(&self,map:String)->rrbtd6_coop::Settings{
        let custom_mode=self.mode.checked_sub(MODES[self.difficulty].len()).and_then(|i|self.custom_modes.get(i)).cloned();
        let division=self.division_on(&map) as u8;
        rrbtd6_coop::Settings{map,difficulty:self.difficulty as u8,mode:if custom_mode.is_some(){0}else{self.mode as u8},custom_mode,division,closed:self.closed,
            powers:if self.chimps(){rrbtd6_coop::POWERS_OFF}else{POWERS[self.powers].0},knowledge:self.knowledge as u8,
            challenge:self.challenge.clone()}
    }
    /// CHIMPS picked (Hard's last built-in mode).
    fn chimps(&self)->bool{self.difficulty==2&&self.mode==MODES[2].len()-1}
    pub fn take_changed(&mut self)->bool{std::mem::take(&mut self.changed)}
    /// A match set from elsewhere (the boss button's "with friends": the event's mode and rules
    /// with its boss): false for a mode the lobby has no row for.
    pub fn set_match(&mut self,mode:&str,challenge:rrbtd6_coop::Challenge)->bool{
        let Some((d,m))=mode_index(mode) else{return false};
        self.difficulty=d as usize;self.mode=m as usize;self.challenge=Some(challenge);self.changed=true;true
    }
    /// The host's Done in the rules editor: the editor's defaults are Standard, anything else
    /// Custom (a mod's game mode is Standard's: Custom rules go back to the plain mode).
    pub(super) fn set_rules(&mut self,rules:rrbtd6_coop::Challenge,mods:Vec<String>){
        self.challenge=(rules!=rrbtd6_coop::Challenge::default()).then_some(rules);
        if self.challenge.is_some()&&self.mode>=MODES[self.difficulty].len(){self.mode=0;}
        self.mods=mods;self.changed=true;
    }
    pub(super) fn difficulty_name(&self)->String{DIFFICULTIES[self.difficulty].to_owned()}
    pub(super) fn mode_label(&self)->String{self.choices(1).get(self.mode).cloned().unwrap_or_default()}
    pub fn bind_session(&mut self,node:&mut Node,session:&super::coop_session::Session){
        if self.net_revision!=session.revision{
            self.net_revision=session.revision;self.editable=!session.active()||session.host;
            self.network_room=session.room.clone();if !self.editable{self.open=None;}
            if let Some(room)=&self.network_room{self.custom_modes=rrbtd6_coop::mods::mode_ids(&room.mods);self.difficulty=room.settings.difficulty as usize;self.mode=room.settings.custom_mode.as_ref().and_then(|id|self.custom_modes.iter().position(|m|m==id)).map_or(room.settings.mode as usize,|i|MODES[self.difficulty].len()+i);self.division=room.settings.division as usize;self.map.clone_from(&room.settings.map);self.closed=room.settings.closed;self.powers=POWERS.iter().position(|p|p.0==room.settings.powers).unwrap_or(POWERS.len()-1);self.knowledge=(room.settings.knowledge as usize).min(KNOWLEDGE.len()-1);self.challenge=room.settings.challenge.clone();self.mods=room.mods.iter().map(|m|m.id.clone()).collect();}
            self.refresh(node);
        }
        // (Also while the room moves to a new host: Reconnecting... on the wheel.)
        let waiting=session.active()&&(session.room.is_none()||session.reconnecting&&!session.running);let failed=session.error;
        // Everyone ready (two or more): the game starts on its own (CountdownToGame: the loading
        // wheel with CoopPublicGameStart, no button).
        let starting=!failed&&session.room.as_ref().is_some_and(|r|r.players.len()>1&&r.players.iter().all(|p|p.ready));
        // (A host whose relay service hasn't answered: the room is open and keeps trying.)
        // (A host who pressed Ready with someone in the room waits for them: that line goes first.)
        let pressed=session.host&&session.room.as_ref().is_some_and(|r|r.players.len()>1&&r.players.iter().any(|p|p.slot==0&&p.ready));
        let relay=!failed&&!starting&&!pressed&&session.relay_waiting&&!session.running;
        // (Nor can a match start while the host's mods are being put together: said the same way.)
        let mods=!failed&&!waiting&&!starting&&!relay&&session.preparing_mods();
        // (The host pressed Ready while a guest still fetches the room's mods or map.)
        let held=!failed&&!waiting&&!starting&&!mods&&pressed&&!session.running;
        // (Nothing else to say: someone's connection goes through the relay.)
        let over=(!failed&&!waiting&&!starting&&!relay&&!mods&&!held&&!session.running).then(||session.room.as_ref().and_then(|r|{
            // (RRBTD6_COOP_OVER_RELAY, autotest looks: the line as if every other player came through the relay.)
            let faked=std::env::var_os("RRBTD6_AUTOTEST").and(std::env::var_os("RRBTD6_COOP_OVER_RELAY")).map(|_|r.players.iter().map(|p|p.slot).filter(|&p|p!=0).collect::<Vec<_>>());
            crate::frontend::coop_session::relay_line(r,faked.as_deref().unwrap_or(&session.over_relay),session.host)
        })).flatten();
        let relay_shown=over.is_some();
        node.set_active(&format!("{BASE}/LoadingObject"),waiting||failed||starting||relay||mods||held||relay_shown);
        // (A failed join or a closed room: the reason and the button back, no spinner.)
        node.set_active(&format!("{BASE}/LoadingObject/LoadingGame/Image"),!failed&&over.is_none());
        // CoopLobbyScreen.UpdateButtonStates @0x180d6f730: the room's rules are the host's. For the others the Ready button is
        // away, and so are the dropdowns' arrows, the map's plus and the split's arrows (each InteractiveObj follows its button);
        // for everyone once the match counts down (gameCountdownStarted).
        let host=self.editable&&!starting;
        node.set_active(&format!("{BASE}/SelectionButton/ReadyButton"),!failed&&self.editable);
        for which in 0..DROPS.len(){node.set_active(&format!("{}/Arrow",drop_path(which)),host);}
        node.set_active(&format!("{BASE}/BgPanel/MapGroup/MapInfoPane/MapPlus"),host);
        for name in ["LeftBtn","RightBtn"]{node.set_active(&format!("{BASE}/BgPanel/MapGroup/CoopDivision/{name}"),host);}
        self.update_offer=failed&&version_mismatch(&session.status);
        // (The host's reason, then the offer.)
        let status=if self.update_offer{format!("{} {}",crate::lang::ours(&session.status),crate::lang::ours("Click here to update RustTD6 (it restarts)."))}
            else if starting{self.text("CoopPublicGameStart","Game starting soon ...").to_owned()}
            else if relay{crate::lang::ours("Connecting to the relay service... Friends can join once it answers.")}
            else if mods{crate::lang::ours("Getting the room's mods ready...")}
            else if held{crate::lang::ours("Waiting for the other players...")}
            else if failed{crate::coop_lost::plain_reason(&session.status)}else if let Some(line)=over{line}else{crate::lang::ours(&session.status)};
        node.set_text(&format!("{BASE}/LoadingObject/LoadingGame/Text"),&status);
        // (The relay line sits above the banner, and so does every other line while the host has the Ready button:
        // the loading wheel's place is behind it.)
        if let Some(text)=node.find_mut(&format!("{BASE}/LoadingObject/LoadingGame/Text")){
            let y=*self.text_y.get_or_insert(text.rt.pos.y);
            text.rt.pos.y=y+if line_goes_up(relay_shown,!failed&&self.editable,starting){RELAY_LINE_UP}else{0.0};
        }
        let preview=preview();
        node.set_active(&format!("{BASE}/BgPanel/Code"),preview||session.invite.is_some()||session.room_code.is_some());
        // The short code when the room code service listed the room (its button copies the room's
        // link), else the long invite.
        let shown=match (&session.room_code,&session.invite){
            (Some(code),_)=>Some((rrbtd6_coop::codes::display(code),"Copy Link")),
            (None,Some(code))=>Some((if code.len()>25&&code.is_ascii(){format!("{}...{}",&code[..12],&code[code.len()-6..])}else{code.clone()},"Copy Invite")),
            _ if preview=>Some(("ABCD-1234".to_owned(),"Copy Link")),
            _=>None,
        };
        if let Some((preview,_))=shown{
            let code=format!("{BASE}/BgPanel/Code");
            node.set_text(&format!("{code}/Insert/CodeInfo"),&preview);
            node.set_text(&format!("{code}/Code Text"),self.text("CoopCopyCode","Copy Code"));
            for path in ["SocialShareBtn/IosShareImg","SocialShareBtn/AndroidShareImg"]{node.set_active(&format!("{code}/{path}"),false);}
            node.set_active(&format!("{code}/Insert/CodeInfo"),!session.code_hidden());
            node.set_active(&format!("{code}/LobbyCodeHidden"),session.code_hidden());
            node.set_active(&format!("{code}/HideCodeToggle"),true);
            node.set_active(&format!("{code}/HideCodeToggle/Off"),session.code_hidden());
            node.set_active(&format!("{code}/Tick"),session.copied_at.is_some_and(|t|macroquad::time::get_time()-t<1.0));
        }
        // Ready! once there's someone to play with (CoopLobbyScreen.PlayerCountChanged: two or more
        // players), and once only (OnReadyClicked: the button goes inactive).
        let ready=session.slot.and_then(|slot|session.room.as_ref()?.players.iter().find(|p|p.slot==slot)).is_some_and(|p|p.ready);
        let others=session.room.as_ref().is_some_and(|r|r.players.len()>1);
        node.set_text(&format!("{BASE}/SelectionButton/ReadyButton/ConfirmText"),self.text("Ready","Ready!"));
        node.set_interactable(&format!("{BASE}/SelectionButton/ReadyButton"),others&&!ready);
        if let Some(room)=&self.network_room{
            for i in 0..4{
                let path=format!("{BASE}/CoopPlayerInfo/PlayerSlot{}",i+1);
                let player=room.players.iter().find(|p|p.slot as usize==i);
                node.set_active(&format!("{path}/OccupiedState"),player.is_some());
                node.set_active(&format!("{path}/EmptySlot"),player.is_none()&&!self.closed[i]);
                node.set_active(&format!("{path}/ClosedSlot"),player.is_none()&&self.closed[i]);
                node.set_active(&format!("{path}/EmptySlot/CloseSlotBtn"),host&&self.slot_button(i));
                node.set_active(&format!("{path}/ClosedSlot/OpenSlotBtn"),host&&self.slot_button(i));
                if let Some(player)=player{
                    node.set_text(&format!("{path}/OccupiedState/Name"),&player.name);
                    for child in ["CustomBanner","LvlStar","Difficulty","HeroIcon","NoHeroIcon","InfoButton","HeroIconChangeFx"]{node.set_active(&format!("{path}/OccupiedState/{child}"),false);}
                    node.set_active(&format!("{path}/OccupiedState/Ribbon/HostIndicator"),i==0);
                }
            }
        }
    }
    pub(super) fn set_loc(&mut self, node: &mut Node, loc: std::collections::HashMap<String, String>) {
        self.loc = loc;
        node.set_text(&format!("{BASE}/BgPanel/CoopGameTypeBg/Text"), self.text("Mode Standard", "Standard"));
        node.set_text(&format!("{SETTINGS}/PowersLbl"), &crate::lang::ours("Powers:"));
        node.set_text(&format!("{SETTINGS}/KnowledgeLbl"), &crate::lang::ours("Monkey Knowledge:"));
    }
    fn text<'a>(&'a self, key: &str, fallback: &'a str) -> &'a str {
        self.loc.get(key).map(String::as_str).unwrap_or(fallback)
    }
    pub fn dismiss(&mut self,node:&mut Node)->bool{
        if self.open.take().is_none(){return false;}self.refresh(node);true
    }
    /// Drives CoopLobbyUI's continuous spinners: PlayerSlot EmptySlot/LoadingIcon
    /// (CustomRotationAnimator: 0.5 rev/s CCW) and LoadingGame/Image/Spinner (SmallLoadingIdle: 5.317s).
    pub(super) fn animate(&self, node: &mut Node) {
        let now = macroquad::time::get_time();
        let slot_rot = -((now * 180.0) % 360.0) as f32;
        for i in 1..=4 {
            if let Some(n) = node.find_mut(&format!("{BASE}/CoopPlayerInfo/PlayerSlot{i}/EmptySlot/LoadingIcon"))
                && n.active { n.rt.rot = slot_rot; }
        }
        if node.find(&format!("{BASE}/LoadingObject")).is_some_and(|l| l.active)
            && let Some(n) = node.find_mut(&format!("{BASE}/LoadingObject/LoadingGame/Image/Spinner")) {
                n.rt.rot = -((now * (360.0 / 5.3166666)) % 360.0) as f32;
            }
    }
    /// CoopLobbyScreen.RefreshOpenCloseButtons @0x180d6d030: Close Slot shows on the last empty slot only (never the first
    /// two: a room is for two at least), Open Slot on the first closed one only.
    fn slot_button(&self,i:usize)->bool{
        let taken=|i:usize|self.network_room.as_ref().is_some_and(|r|r.players.iter().any(|p|p.slot as usize==i));
        if self.closed[i]{return (0..i).all(|j|!self.closed[j]||taken(j));}
        i>=2&&!taken(i)&&(i+1..4).all(|j|self.closed[j]||taken(j))
    }
    pub fn modal_path(&self)->Option<String>{self.open.map(|i|format!("{}/Template",drop_path(i)))}
    /// Receives a release after the shared scroll controller ruled out a drag.
    pub fn click(&mut self,node:&mut Node,pointer:Vec2){
        let hit=|n:&Node,p:&str|n.rect(p).is_some_and(|r|r.contains(pointer));
        if self.update_offer&&hit(node,&format!("{BASE}/LoadingObject")){update_through_launcher();return;}
        if let Some(which)=self.open{
            let vp=format!("{}/Template/Viewport",drop_path(which));
            let in_view=node.in_view(&vp,pointer);
            let path=format!("{vp}/Content");
            let choice=in_view.then(||(0..self.choices(which).len()).find(|i|hit(node,&format!("{path}/Option{i}")))).flatten();
            if let Some(i)=choice{match which{
                0=>{self.difficulty=i;self.mode=0;},
                // (Picking CHIMPS turns Monkey Knowledge off, as the mode has it; the host may
                // turn it back on.)
                1=>{self.mode=i;if self.chimps(){self.knowledge=rrbtd6_coop::KNOWLEDGE_OFF as usize;}},
                2=>self.powers=i,_=>self.knowledge=i,
                }self.changed=true;}
            self.open=None;self.refresh(node);return;
        }
        // Mods: the host edits the rules and mods, everyone else reads them.
        if hit(node,MODS_BUTTON){self.edit_request=Some(!self.editable);return;}
        if !self.editable{return;}
        for i in 0..4{if (i!=2||!self.chimps())&&hit(node,&drop_path(i)){self.open=Some(i);self.refresh(node);return;}}
        for (name,delta) in [("LeftBtn",DIVISIONS.len()-1),("RightBtn",1)]{
            if hit(node,&format!("{BASE}/BgPanel/MapGroup/CoopDivision/{name}")){self.division=(self.division+delta)%DIVISIONS.len();self.changed=true;self.refresh(node);return;}
        }
        for i in 1..4{
            let path=format!("{BASE}/CoopPlayerInfo/PlayerSlot{}",i+1);
            if !self.slot_button(i){continue;}
            if hit(node,&format!("{path}/EmptySlot/CloseSlotBtn"))||hit(node,&format!("{path}/ClosedSlot/OpenSlotBtn")){self.closed[i]= !self.closed[i];self.changed=true;self.refresh(node);return;}
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use serde_json::json;
    #[test]
    fn one_slot_closes_and_one_opens(){
        let mut l=Lobby::new(&mut Node::from_json(&json!({"name":"Scene"})));
        let on=|l:&Lobby|(0..4).filter(|&i|l.slot_button(i)).collect::<Vec<_>>();
        assert_eq!(on(&l),[3]);l.closed[3]=true;assert_eq!(on(&l),[2,3]);l.closed[2]=true;assert_eq!(on(&l),[2],"two are always left");
    }
    #[test]
    fn a_boss_rooms_mode_is_a_lobby_row(){
        assert_eq!(mode_index("Medium"),Some((1,0)));
        assert_eq!(mode_index("CHIMPS"),Some((2,6)));
        for d in 0..3u8{for m in 0..7u8{if let Some(n)=mode_name(d,m){assert_eq!(mode_index(&n),Some((d,m)));}}}
        assert_eq!(mode_index("Medium Sandbox"),None);
    }
    #[test]
    fn only_a_version_refusal_offers_the_update(){
        // (The host's refusals: an update offered only when updating this copy is the fix.)
        let host=rrbtd6_coop::Build{app:"0.825".into(),commit:"c".into(),btd6:"58.0".into(),platform:"windows-x86_64".into()};
        assert!(version_mismatch(&rrbtd6_coop::identity::mismatch(&host,Some(&rrbtd6_coop::Build{app:"0.824".into(),..host.clone()}))));
        assert!(!version_mismatch(&rrbtd6_coop::identity::mismatch(&host,Some(&rrbtd6_coop::Build{app:"0.826".into(),..host.clone()}))),"the host is the one to update");
        assert!(!version_mismatch(&rrbtd6_coop::identity::mismatch(&host,Some(&rrbtd6_coop::Build{btd6:"57.1".into(),..host.clone()}))));
        assert!(!version_mismatch(&rrbtd6_coop::identity::mismatch(&host,Some(&host))));
        assert!(!version_mismatch("That room code or invite is wrong, or the room has closed. Ask the host for a new code."));
    }
    #[test]
    fn powers_rule_is_the_hosts_choice_and_off_in_chimps(){
        let mut node=Node::from_json(&json!({"name":"Scene","active":true}));
        let mut lobby=Lobby::new(&mut node);
        assert_eq!(lobby.choices(2),["Simple","All Powers","Powers + Insta Monkeys","None"]);
        let rules:Vec<u8>=(0..4).map(|i|{lobby.powers=i;lobby.settings("Logs".into()).powers}).collect();
        assert_eq!(rules,[rrbtd6_coop::POWERS_UTILITY,rrbtd6_coop::POWERS_ON,rrbtd6_coop::POWERS_INSTAS,rrbtd6_coop::POWERS_OFF]);
        lobby.powers=0;
        assert_eq!(rrbtd6_coop::Settings::default().powers,rrbtd6_coop::POWERS_UTILITY,"a new room's");
        lobby.difficulty=2;lobby.mode=MODES[2].len()-1;
        assert_eq!(lobby.settings("Logs".into()).powers,rrbtd6_coop::POWERS_OFF);
        assert!(lobby.settings("Logs".into()).valid());
        assert_eq!(lobby.settings("Logs".into()).knowledge,rrbtd6_coop::KNOWLEDGE_ALL);
        // A room from an older client has no rule: all Powers.
        let old:rrbtd6_coop::Settings=serde_json::from_value(json!({"map":"Logs","difficulty":1,"mode":0,"division":4,"closed":[false,false,false,false]})).unwrap();
        assert_eq!(old.powers,rrbtd6_coop::POWERS_ON);
    }
    #[test]
    fn lobby_has_no_room_mods_button(){
        let mut node=Node::from_json(&json!({"name":"Scene","active":true,"children":[{"name":"Canvas","active":true,"children":[
            {"name":"CoopLobbyScreen","active":true,"children":[{"name":"BgPanel","active":true},{"name":"SelectionButton","active":true,"children":[
                {"name":"ReadyButton","active":true,"children":[{"name":"ConfirmText","active":true}]}]}]}]}]}));
        let _lobby=Lobby::new(&mut node);
        // Mods are chosen before the room opens (Create Match (Mods)), not in the lobby.
        assert!(node.find(&format!("{BASE}/BgPanel/RoomMods")).is_none());
    }
    #[test]
    fn rules_from_the_editor_set_the_match_type_and_label(){
        let mut node=Node::from_json(&json!({"name":"Scene","active":true}));
        let mut lobby=Lobby::new(&mut node);
        lobby.custom_modes=vec!["my_mode".into()];lobby.mode=MODES[1].len();
        // The editor's defaults: Standard, the mod's mode kept.
        lobby.set_rules(rrbtd6_coop::Challenge::default(),vec!["a".into()]);
        assert!(lobby.challenge.is_none());assert_eq!(lobby.mode,MODES[1].len());
        assert_eq!(lobby.settings("Logs".into()).custom_mode.as_deref(),Some("my_mode"));
        assert_eq!(match_label(lobby.challenge.as_ref(),lobby.mods.len()),"Standard + 1 Mod");
        // Custom rules: no mod mode.
        lobby.set_rules(rrbtd6_coop::Challenge{lives:5,..Default::default()},vec!["a".into(),"b".into()]);
        assert!(lobby.challenge.is_some());assert_eq!(lobby.mode,0);
        assert_eq!(match_label(lobby.challenge.as_ref(),lobby.mods.len()),"Custom Rules + 2 Mods");
        assert_eq!(match_label(lobby.challenge.as_ref(),0),"Custom Rules");
        // A boss room says its boss.
        let boss=|elite|rrbtd6_coop::Challenge{boss:Some(rrbtd6_coop::ChallengeBoss{family:"Vortex".into(),elite,rounds:vec![40],..Default::default()}),..Default::default()};
        assert_eq!([match_label(Some(&boss(false)),0),match_label(Some(&boss(true)),1)],["Vortex","Vortex - Elite + 1 Mod"]);
    }
    /// The host's room, as a guest's lobby receives it: every rule comes through (Custom rules,
    /// mods, a mod's game mode, Powers, Knowledge, closed slots), and what the lobby would send
    /// back is the room's settings unchanged.
    #[test]
    fn the_hosts_rules_reach_the_lobby_and_go_back_unchanged(){
        let mut node=Node::from_json(&json!({"name":"Scene","active":true}));
        let mut lobby=Lobby::new(&mut node);
        let manifest=|id:&str,modes:&[&str]|json!({"id":id,"content":modes.iter().map(|m|json!({"op":"mode","id":m})).collect::<Vec<_>>()}).to_string();
        let package=|id:&str,modes:&[&str]|rrbtd6_coop::mods::ModPackage{id:id.into(),version:"1.0.0".into(),digest:String::new(),manifest:manifest(id,modes),assets:Vec::new(),images:Vec::new(),size:0};
        let rules=rrbtd6_coop::Challenge{towers:vec![rrbtd6_coop::ChallengeTower{tower:"DartMonkey".into(),max:2,blocked:[0,1,5]}],
            lives:7,cash:900,all_camo:true,disable_powers:true,round_sets:vec!["AlternateRoundSet".into()],..Default::default()};
        let room=|settings:rrbtd6_coop::Settings,revision:u64|rrbtd6_coop::Room{revision,settings,players:Vec::new(),
            mods:vec![package("versus",&["lanes","duel"]),package("plain",&[])]};
        let custom=rrbtd6_coop::Settings{map:"Logs".into(),difficulty:2,mode:3,division:2,closed:[false,true,false,true],
            powers:rrbtd6_coop::POWERS_UTILITY,knowledge:rrbtd6_coop::KNOWLEDGE_OFF,challenge:Some(rules.clone()),custom_mode:None};
        let mut session=super::super::coop_session::Session::default();
        session.room=Some(room(custom.clone(),3));session.revision=3;
        lobby.bind_session(&mut node,&session);
        assert_eq!(lobby.challenge.as_ref(),Some(&rules));
        assert_eq!(lobby.mods,["versus","plain"]);
        assert_eq!(lobby.custom_modes,["duel","lanes"],"the mods' game modes, sorted");
        assert_eq!(lobby.settings("Logs".into()),custom);
        // A mod's game mode, picked by id: shown after the built-in modes and sent back by id.
        let modded=rrbtd6_coop::Settings{custom_mode:Some("lanes".into()),mode:0,challenge:None,difficulty:1,..custom.clone()};
        session.room=Some(room(modded.clone(),4));session.revision=4;
        lobby.bind_session(&mut node,&session);
        assert_eq!(lobby.mode,MODES[1].len()+1);
        assert!(lobby.challenge.is_none(),"Standard again: the Custom rules are gone");
        assert_eq!(lobby.settings("Logs".into()),modded);
        // Nothing is read again until the room changes.
        lobby.powers=2;
        lobby.bind_session(&mut node,&session);
        assert_eq!(lobby.powers,2);
        // A newer host's rule this build doesn't know is read as the nearest one it does.
        let newer=rrbtd6_coop::Settings{powers:9,knowledge:9,..modded};
        session.room=Some(room(newer,5));session.revision=5;
        lobby.bind_session(&mut node,&session);
        assert_eq!((lobby.powers,lobby.knowledge),(POWERS.len()-1,KNOWLEDGE.len()-1));
        assert!(lobby.settings("Logs".into()).valid());
    }
    /// Every map starts without a split; one picked by hand stays while the map does. The lobby's picture
    /// shows what the match uses: halves for up to two players, whatever slots are open (2026-12-30: two players with four open
    /// slots saw quarters and got halves, so half of what looked like theirs was red).
    #[test]
    fn a_map_starts_without_a_split_and_the_picture_shows_the_players_areas(){
        let path=format!("{BASE}/BgPanel/MapGroup/MapInfoPane/MapMask/CoopMapDivisions/Vertical");
        let mut tree=json!({"name":"Scene","active":true,"children":[]});
        for part in path.split('/').rev().fold(vec![json!({"name":"2P"}),json!({"name":"4P"})],|kids,name|vec![json!({"name":name,"children":kids})]){tree["children"].as_array_mut().unwrap().push(part);}
        let mut node=Node::from_json(&tree);let mut lobby=Lobby::new(&mut node);
        assert_eq!((lobby.settings("Split".into()).division,lobby.settings("Logs".into()).division),(4,4));
        let mut session=super::super::coop_session::Session::default();
        let mut show=|settings:rrbtd6_coop::Settings,players:usize,revision:u64|{
            let players=(0..players as u8).map(|slot|serde_json::from_value(json!({"slot":slot,"name":"P","ready":false,"connected":true})).unwrap()).collect();
            session.room=Some(rrbtd6_coop::Room{revision,settings,players,mods:Vec::new()});session.revision=revision;
            lobby.bind_session(&mut node,&session);
            let shown=|n:&str|node.find(&format!("{path}/{n}")).is_some_and(|n|n.active);
            (shown("2P"),shown("4P"),lobby.settings("Split".into()).division,lobby.settings("Logs".into()).division)
        };
        let on=|map:&str,division:u8|rrbtd6_coop::Settings{map:map.into(),division,..Default::default()};
        assert_eq!(show(on("Split",1),2,1),(true,false,1,4));
        assert_eq!(show(on("Split",1),3,2),(false,true,1,4));
        assert_eq!(show(on("Split",4),2,3).2,4,"picked by hand: it stays while the map does");
        assert_eq!(show(on("Logs",0),2,4),(true,false,4,0),"and the next map starts without one again");
    }
    #[test]
    fn dropdown_release_changes_difficulty_and_discards_incompatible_mode(){
        let dropdown=|name:&str|json!({"name":name,"children":[{"name":"Text"},{"name":"Template","children":[
            {"name":"Viewport","children":[{"name":"Content","children":[{"name":"Item","rect":{"size":[0,120]},"children":[{"name":"Item Label"},{"name":"Item Selected"}]}]}]}]}]});
        let mut node=Node::from_json(&json!({"name":"Scene","children":[{"name":"Canvas","children":[{"name":"CoopLobbyScreen","children":[
            {"name":"BgPanel","children":[{"name":"StandardMatchUI","children":[dropdown("DiffDropdown"),dropdown("GameModeDropdown")]}]}]}]}]}));
        fn enable(n:&mut Node){n.active=true;for c in &mut n.children{enable(c);}}
        enable(&mut node);
        let mut lobby=Lobby::new(&mut node);lobby.difficulty=2;lobby.mode=6;lobby.open=Some(0);lobby.refresh(&mut node);
        let vp=format!("{SETTINGS}/DiffDropdown/Template/Viewport");
        let row=format!("{vp}/Content/Option0");
        node.find_mut(&vp).unwrap().screen=Rect::new(0.0,100.0,200.0,120.0);
        node.find_mut(&row).unwrap().screen=Rect::new(10.0,10.0,100.0,40.0);
        lobby.click(&mut node,vec2(20.0,20.0));
        assert_eq!((lobby.difficulty,lobby.mode),(2,6),"option outside viewport must not select");
        lobby.open=Some(0);lobby.refresh(&mut node);
        node.find_mut(&row).unwrap().screen=Rect::new(10.0,120.0,100.0,40.0);
        lobby.click(&mut node,vec2(20.0,130.0));
        assert_eq!((lobby.difficulty,lobby.mode),(0,0));assert!(lobby.open.is_none());
        assert_eq!(node.find(&format!("{SETTINGS}/GameModeDropdown/Template/Viewport/Content")).unwrap().children.len(),3);
        assert!(!node.find(&format!("{SETTINGS}/DiffDropdown/Template")).unwrap().active);
    }
}

fn autotest_powers()->Option<usize>{autotest_env("RRBTD6_COOP_POWERS").and_then(|v|v.parse().ok()).filter(|&p|p<POWERS.len())}
/// Autotest: a new room's Powers rule, RRBTD6_COOP_POWERS' or the default.
pub fn autotest_powers_rule()->u8{POWERS[autotest_powers().unwrap_or(0)].0}
/// Autotest: RRBTD6_COOP_MODE=<game.json's mode name, as "Hard HalfCash">: the room's difficulty and mode.
pub fn autotest_mode()->Option<(u8,u8)>{mode_index(&autotest_env("RRBTD6_COOP_MODE")?)}
/// Autotest: RRBTD6_COOP_CUSTOM's rules. 1: Custom rules with 100 starting cash;
/// round=<n>[:cash=<n>][:lives=<n>][:end=<n>][:towers=<n>]: from that round.
/// boss:<family>[:elite][:lives=<n>][:cash=<n>]: that boss on its usual rounds (40, 60...), from
/// round 40 (the boss at once), with 20000 cash and 100000 lives unless given; :nomk without
/// Monkey Knowledge.
pub fn autotest_challenge()->Option<rrbtd6_coop::Challenge>{
    let v=autotest_env("RRBTD6_COOP_CUSTOM")?;
    let Some(boss)=v.strip_prefix("boss:") else{
        // round=<n>[:cash=<n>][:lives=<n>]: plain Custom rules from that round (late-match tests).
        let mut rules=rrbtd6_coop::Challenge{cash:100,..Default::default()};
        for part in v.split(':'){match part.split_once('='){
            Some(("round",n))=>if let Ok(n)=n.parse(){rules.start_round=n;},
            Some(("cash",n))=>if let Ok(n)=n.parse(){rules.cash=n;},
            Some(("lives",n))=>if let Ok(n)=n.parse(){rules.lives=n;rules.max_lives=n;},
            Some(("end",n))=>if let Ok(n)=n.parse(){rules.end_round=n;},
            Some(("towers",n))=>if let Ok(n)=n.parse(){rules.max_towers=n;},
            _=>{},
        }}
        return Some(rules)
    };
    let mut parts=boss.split(':');
    let family=parts.next().filter(|f|!f.is_empty()).unwrap_or("Bloonarius").to_owned();
    let mut rules=rrbtd6_coop::Challenge{cash:20000,lives:100000,max_lives:100000,start_round:40,..Default::default()};
    let mut elite=false;
    for part in parts{
        match part.split_once('='){
            None if part=="elite"=>elite=true,
            // (nomk: no Monkey Knowledge, for test copies that can't build the room's set.)
            None if part=="nomk"=>rules.disable_mk=true,
            Some(("lives",n))=>if let Ok(n)=n.parse(){rules.lives=n;rules.max_lives=n;},
            Some(("cash",n))=>if let Ok(n)=n.parse(){rules.cash=n;},
            _=>{},
        }
    }
    rules.boss=Some(rrbtd6_coop::ChallengeBoss{family,elite,rounds:crate::boss_event::SPAWN_ROUNDS.to_vec(),..Default::default()});
    Some(rules)
}

#[cfg(test)]
mod status_line_tests {
    use super::line_goes_up;
    /// "Connecting to the relay service..." was half behind the host's Ready button.
    #[test]
    fn a_hosts_status_line_is_not_behind_ready() {
        assert!(line_goes_up(false, true, false));
        assert!(line_goes_up(true, false, false));
        assert!(!line_goes_up(false, false, false), "a guest's wheel keeps its place");
        assert!(!line_goes_up(false, true, true), "counting down keeps the game's place");
    }
}
