//! BossEventScreen in Boss Challenge mode (the home Bosses button, DEVIATIONS.md "Main menu"): any
//! boss the install has on any map, Normal or Elite, alone or in co-op (BossEventScreen
//! SetupBossChallenge / SelectBoss / MapSelectClicked / StartChallengeClicked, VERIFIED-DECOMP
//! @0x180d22070 / @0x180d21230 / @0x180d1f0f0 / @0x180d229f0; the rules: boss_event::challenge_body).
//! Battle Mode, records and leaderboards have no service here; Couch Co-op isn't in RustTD6.
use crate::uitree::Node;
use std::collections::HashMap;

const BASE:&str="Canvas/BossEventScreen";
const MODE:&str="Canvas/BossEventScreen/BossChallengeMode";
const SELECT:&str="Canvas/BossEventScreen/BossSelectPanel";
const BOSSES:&str="Canvas/BossEventScreen/BossSelectPanel/Panel/ScrollRect/Mask/Content";
const MAPS:&str="Canvas/BossEventScreen/BossChallengeMapSelect";
const MAP_GRID:&str="Canvas/BossEventScreen/BossChallengeMapSelect/ScrollRect/Content";
/// MapSelectPanel's difficulty toggles, MapDifficulty 0-3.
const TABS:[&str;4]=["BeginnerBtn","IntermediateBtn","AdvancedBtn","ExpertBtn"];

/// What the screen asks the front end for.
pub(super) enum Out{Start,Coop,Continue,Event}

/// The challenge being set up (the profile's +0x568 boss and +0x570 map: this session's; the map
/// starts as InGameData.ValidateMapId's default, Monkey Meadow, id Tutorial).
pub(super) struct BossChallenge{
    pub boss:&'static str,
    pub map:String,
    /// BossSelectPanel open, with the boss highlighted in it.
    picking:Option<&'static str>,
    /// Since when the Continue button has been there (its flash).
    continue_since:Option<f64>,
    /// The map select open, on this difficulty.
    maps:Option<usize>,
    bosses_built:Vec<&'static str>,
    maps_built:Option<usize>,
    scroll:super::ScrollState,
    drag:Option<super::ScrollDrag>,
    origin:Option<macroquad::math::Vec2>,
}
impl BossChallenge{
    pub fn new()->Self{
        // (Developer only: RRBTD6_BOSS_MAP=<map id> in an autotest picks the map, whose grid is
        // picked by a pointer press autotest clicks can't make.)
        let map=std::env::var_os("RRBTD6_AUTOTEST").and_then(|_|std::env::var("RRBTD6_BOSS_MAP").ok()).unwrap_or_else(||"Tutorial".into());
        Self{boss:"Bloonarius",map,picking:None,continue_since:None,maps:None,bosses_built:Vec::new(),maps_built:None,scroll:Default::default(),drag:None,origin:None}
    }
    /// SetupBossChallenge: the saved boss, unless it is the live event's (that one is the event's to
    /// play: BossType 0, or 1 when the event's is 0); one the install has.
    pub fn open(&mut self,available:&[&'static str],event:Option<&str>){
        self.picking=None;self.maps=None;
        if Some(self.boss)==event||!available.contains(&self.boss){
            self.boss=available.iter().copied().find(|b|Some(*b)!=event).unwrap_or("Bloonarius");
        }
    }
    pub fn update(&mut self,m:&mut Node,root:&std::path::Path,loc:&HashMap<String,String>,maps:&[(super::MapEntry,String)],
        available:&[&'static str],event:Option<&str>,elite:bool,scale:f32)->Option<Out>{
        let t=|k:&str|loc.get(k).cloned().unwrap_or_else(||crate::spaced(k));
        m.set_active(MODE,true);
        for path in ["EventTimer","BottomBar/StartBossEventBtn","BottomBar/StartBossEventBtnDisabled","BottomBar/RankedMode","BottomBar/Leaderboards",
            "BossModeButtons/ChallengeBtn","TopInfo/IntroPanelButton"]{m.set_active(&format!("{BASE}/{path}"),false);}
        // (Only a live event gives a mode to switch to.)
        m.set_active(&format!("{BASE}/BossModeButtons"),event.is_some());
        m.set_active(&format!("{BASE}/BossModeButtons/EventButton"),event.is_some());
        m.set_active(&format!("{BASE}/BossModeButtons/EventButton/EventTimer"),false);
        for path in ["CouchCoop","RightPanel/Records","RightPanel/BCRankedMode"]{m.set_active(&format!("{MODE}/{path}"),false);}
        // DisplayBossChallengeRecords with none: No Records, its picture by whether this boss was
        // ever beaten at this difficulty (our save's boss tiers).
        let beaten=crate::boss_event::family(self.boss).is_some_and(|f|crate::local_profile::get(root).boss_tiers.get(&crate::local_profile::boss_key(f,elite)).copied().unwrap_or(0)!=0);
        m.set_active(&format!("{MODE}/RightPanel/No Records"),true);
        m.set_active(&format!("{MODE}/RightPanel/No Records/BossDefeatedImage"),beaten);
        m.set_active(&format!("{MODE}/RightPanel/No Records/BossNotDefeatedImage"),!beaten);
        // The map (SetMapDisplay: MapSet details' sprite and name).
        let entry=maps.iter().map(|(e,_)|e).find(|e|e.id.eq_ignore_ascii_case(&self.map));
        m.set_sprite(&format!("{MODE}/RightPanel/Map/MapMask/MapImage"),entry.and_then(|e|e.sprite.as_deref()));
        m.set_text(&format!("{MODE}/RightPanel/MapName"),&t(&self.map));
        m.set_text(&format!("{MODE}/BottomBar2/ChangeBossObject/ChangeBossBtn/Text"),&t("ChangeBoss"));
        m.set_sprite(&format!("{MODE}/BottomBar2/ChangeBossObject/ChangeBossBtn/Icon"),crate::boss_event::sprite(root,self.boss,"normalBtn").as_deref());
        // SetSavedGameButtons: this boss's save, with its map, difficulty and round.
        let saved=crate::saved_games::summary(root,&crate::saved_games::boss_key(self.boss));
        m.set_active(&format!("{MODE}/CurrentSave"),saved.is_some());
        m.set_active(&format!("{MODE}/BottomBar2/Buttons/ContinueBtn"),saved.is_some());
        // Its Glow (CustomColorAnimator, once: white to clear over a second at double speed).
        let since=if saved.is_some(){*self.continue_since.get_or_insert_with(macroquad::time::get_time)}else{self.continue_since=None;0.0};
        m.set_img_color(&format!("{MODE}/BottomBar2/Buttons/ContinueBtn/Glow"),macroquad::color::Color::new(1.0,1.0,1.0,(1.0-(macroquad::time::get_time()-since)*2.0).clamp(0.0,1.0) as f32));
        if let Some(s)=&saved{
            // (The save has the map's name in small letters.)
            let map=s["map"].as_str().unwrap_or("");
            let map=maps.iter().find(|(e,_)|e.id.eq_ignore_ascii_case(map)).map_or(map,|(e,_)|e.id.as_str());
            m.set_text(&format!("{MODE}/CurrentSave/Info/MapText "),&format!("{}: {}",t("Map"),t(map)));
            m.set_text(&format!("{MODE}/CurrentSave/Info/ModeText"),&t(if s["bossElite"]==true{"Elite"}else{"Normal"}));
            m.set_text(&format!("{MODE}/CurrentSave/Info/RoundText"),&loc.get("RoundX").cloned().unwrap_or_else(||"Round {0}".into()).replace("{0}",&s["round"].as_i64().unwrap_or(0).to_string()));
            m.set_text(&format!("{MODE}/CurrentSave/SaveBtn/Title"),&t("CurrentSave"));
        }
        m.set_text(&format!("{MODE}/BottomBar2/Buttons/StartBossChallengeBtn/StartBossEventBtnTxt"),&t("StartBossChallenge"));
        if let Some(sel)=self.picking{return self.pick(m,root,loc,available,event,sel);}
        m.set_active(SELECT,false);
        if let Some(tab)=self.maps{return self.choose_map(m,maps,tab,scale);}
        m.set_active(MAPS,false);
        if m.clicked(&format!("{MODE}/BottomBar2/ChangeBossObject/ChangeBossBtn")){self.picking=Some(self.boss);}
        if m.clicked(&format!("{MODE}/RightPanel/Map/MapButton")){
            self.maps=Some(entry.map_or(0,|e|e.difficulty.min(3)));self.scroll=Default::default();
        }
        if m.clicked(&format!("{BASE}/BossModeButtons/EventButton")){return Some(Out::Event);}
        if m.clicked(&format!("{MODE}/Coop/CoopBtn")){return Some(Out::Coop);}
        if saved.is_some()&&(m.clicked(&format!("{MODE}/BottomBar2/Buttons/ContinueBtn"))||m.clicked(&format!("{MODE}/CurrentSave/SaveBtn"))){return Some(Out::Continue);}
        if m.clicked(&format!("{MODE}/BottomBar2/Buttons/StartBossChallengeBtn")){return Some(Out::Start);}
        None
    }
    /// BossSelectPanel (Open / SelectBoss @0x180d3e170 / @0x180d3e580): one BossSelectButton per
    /// boss with its BossData icon; the event's boss offers Go to Event instead of OK.
    fn pick(&mut self,m:&mut Node,root:&std::path::Path,loc:&HashMap<String,String>,available:&[&'static str],event:Option<&str>,sel:&'static str)->Option<Out>{
        let t=|k:&str|loc.get(k).cloned().unwrap_or_else(||crate::spaced(k));
        m.set_active(SELECT,true);
        if self.bosses_built.as_slice()!=available&&let Some(content)=m.find_mut(BOSSES)
            &&let Some(template)=content.children.iter().find(|c|c.name=="BossButton").cloned(){
            content.children.retain(|c|c.name=="BossButton");
            for boss in available{let mut b=template.clone();b.name=format!("Boss_{boss}");b.active=true;content.children.push(b);}
            self.bosses_built=available.to_vec();
        }
        for boss in available{
            let path=format!("{BOSSES}/Boss_{boss}");
            m.set_sprite(&format!("{path}/Icon"),crate::boss_event::sprite(root,boss,"normalBtn").as_deref());
            m.set_active(&format!("{path}/Selected"),*boss==sel);
            m.set_active(&format!("{path}/InEventObj"),Some(*boss)==event);
            if m.clicked(&path){self.picking=Some(boss);}
        }
        m.set_text(&format!("{SELECT}/Panel/Banner/Title"),&t("SelectABoss"));
        m.set_text(&format!("{SELECT}/Panel/BossInfo/BossName"),&t(sel));
        m.set_text(&format!("{SELECT}/Panel/BossInfo/BossInfoTxt"),&loc.get(&format!("{sel}InfoPanelDescription")).cloned().unwrap_or_default());
        let is_event=Some(sel)==event;
        m.set_active(&format!("{SELECT}/Panel/OKButton"),!is_event);
        m.set_active(&format!("{SELECT}/Panel/EventButton"),is_event);
        m.set_active(&format!("{SELECT}/Panel/EventButton/Rewards"),false);
        if is_event&&m.clicked(&format!("{SELECT}/Panel/EventButton")){self.picking=None;return Some(Out::Event);}
        if !is_event&&m.clicked(&format!("{SELECT}/Panel/OKButton")){self.boss=sel;self.picking=None;}
        if m.clicked(&format!("{SELECT}/Close")){self.picking=None;}
        None
    }
    /// MapSelectPanel (MapSelectClicked / RecieveMapInfo @0x180d21080): the maps of one difficulty,
    /// with the previous / next difficulty buttons; a map picks it. (No defeated skulls: no records.)
    fn choose_map(&mut self,m:&mut Node,maps:&[(super::MapEntry,String)],tab:usize,scale:f32)->Option<Out>{
        m.set_active(MAPS,true);
        for path in ["AllMapsDefeated","JewelBar/HideDefeated","BottomBar/HideDefeated "]{m.set_active(&format!("{MAPS}/{path}"),false);}
        let list:Vec<&super::MapEntry>=maps.iter().map(|(e,_)|e).filter(|e|e.difficulty.min(3)==tab&&!e.browser).collect();
        if self.maps_built!=Some(tab)&&let Some(template)=m.find(&format!("{MAPS}/MapDisplayPrefab")).cloned()
            &&let Some(content)=m.find_mut(MAP_GRID){
            if self.origin.is_none(){self.origin=Some(content.rt.pos);}
            content.children=list.iter().map(|e|{let mut d=template.clone();d.name=format!("Map_{}",e.id);d.active=true;d}).collect();
            self.maps_built=Some(tab);
        }
        for e in &list{m.set_sprite(&format!("{MAP_GRID}/Map_{}/MapImage",e.id),e.sprite.as_deref());}
        for (i,name) in TABS.iter().enumerate(){
            let path=format!("{MAPS}/BottomBar/MapDifficulties/{name}");
            m.set_active(&format!("{path}/BgSelectedGlow"),i==tab);
            if m.clicked(&path){self.maps=Some(i);self.scroll=Default::default();}
        }
        if m.clicked(&format!("{MAPS}/BottomBar/PrevDifficultyBtn")){self.maps=Some(tab.saturating_sub(1));self.scroll=Default::default();}
        if m.clicked(&format!("{MAPS}/BottomBar/NextDifficultyBtn")){self.maps=Some((tab+1).min(3));self.scroll=Default::default();}
        // The grid scrolls; a press that wasn't a drag picks the map under it.
        use macroquad::prelude::*;
        let view=format!("{MAPS}/ScrollRect");
        let area=m.rect(&view).unwrap_or_default();let limit=super::scroll_limit(m,&view,MAP_GRID,scale);
        let input=super::ScrollInput{pointer:mouse_position().into(),pressed:is_mouse_button_pressed(MouseButton::Left),
            held:is_mouse_button_down(MouseButton::Left),released:is_mouse_button_released(MouseButton::Left),wheel:crate::hud::wheel_notches(),
            dt:get_frame_time(),scale};
        let clicked=self.scroll.update(&mut self.drag,0,area,limit,input);
        if let Some(content)=m.find_mut(MAP_GRID){content.rt.pos=self.origin.unwrap_or(content.rt.pos)+macroquad::math::vec2(0.0,self.scroll.offset);}
        if clicked&&area.contains(input.pointer)
            &&let Some(id)=list.iter().find(|e|m.find(&format!("{MAP_GRID}/Map_{}",e.id)).is_some_and(|n|n.screen.contains(input.pointer))).map(|e|e.id.clone()){
            self.map=id;self.maps=None;
        }
        if m.clicked(&format!("{MAPS}/JewelBar/Back")){self.maps=None;}
        None
    }
}
