//! BossEventScreen in Boss Challenge mode (the home Bosses button, DEVIATIONS.md "Main menu"): any
//! boss the install has on any map, Normal or Elite, alone or in co-op (BossEventScreen
//! SetupBossChallenge / SelectBoss / MapSelectClicked / StartChallengeClicked, VERIFIED-DECOMP
//! @0x180d22070 / @0x180d21230 / @0x180d1f0f0 / @0x180d229f0; the rules: boss_event::challenge_body).
//! The records and Battle Mode are the player's own save's (boss_records.rs); leaderboards have no
//! service here, and Couch Co-op isn't in RustTD6.
use crate::boss_records;
use crate::uitree::Node;
use std::collections::HashMap;

const BASE:&str="Canvas/BossEventScreen";
const MODE:&str="Canvas/BossEventScreen/BossChallengeMode";
const SELECT:&str="Canvas/BossEventScreen/BossSelectPanel";
const BOSSES:&str="Canvas/BossEventScreen/BossSelectPanel/Panel/ScrollRect/Mask/Content";
const MAPS:&str="Canvas/BossEventScreen/BossChallengeMapSelect";
const MAP_GRID:&str="Canvas/BossEventScreen/BossChallengeMapSelect/ScrollRect/Content";
/// MapSelectPanel's difficulty toggles, MapDifficulty 0-3.
const RECORDS:&str="Canvas/BossEventScreen/BossChallengeMode/RightPanel/Records";
/// scoringType's DisplayGroup toggles: 0 time, 1 least tiers, 2 least cash.
const SCORING:[&str;3]=["GameTime","LeastTiers","LeastCash"];
const TABS:[&str;4]=["BeginnerBtn","IntermediateBtn","AdvancedBtn","ExpertBtn"];

/// What the screen asks the front end for.
pub(super) enum Out{Start,Coop,Continue,Event}

/// The challenge being set up (kept in the profile, Profile::boss_pick; the map starts as
/// InGameData.ValidateMapId's default, Monkey Meadow, id Tutorial).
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
    /// Whether this visit has asked if the information panel shows by itself.
    info_asked:bool,
    /// Battle Mode (selectedChallengeBossRanked) and what it is played for (scoringType: 0 time, 1 least
    /// tiers, 2 least cash).
    pub ranked:bool,
    pub scoring:u8,
    /// The records dropdown: its category (0 Best, else the number of players), and whether its list is open.
    category:usize,
    list_open:bool,
    /// The boss, difficulty and map the category was picked for (another one starts at Best).
    category_of:String,
    list_h:Option<f32>,
    /// The map select's Hide Defeated.
    hide_defeated:bool,
    /// The pick as saved; none before the profile was read.
    saved:Option<crate::local_profile::BossPick>,
}
impl BossChallenge{
    pub fn new()->Self{
        // (Developer only: RRBTD6_BOSS_MAP=<map id> in an autotest picks the map, whose grid is
        // picked by a pointer press autotest clicks can't make.)
        let map=std::env::var_os("RRBTD6_AUTOTEST").and_then(|_|std::env::var("RRBTD6_BOSS_MAP").ok()).unwrap_or_else(||"Tutorial".into());
        // (And RRBTD6_BOSS=<family> its boss.)
        let boss=std::env::var_os("RRBTD6_AUTOTEST").and_then(|_|std::env::var("RRBTD6_BOSS").ok()).and_then(|b|crate::boss_event::family(&b)).unwrap_or("Bloonarius");
        Self{boss,map,picking:None,continue_since:None,maps:None,bosses_built:Vec::new(),maps_built:None,scroll:Default::default(),drag:None,origin:None,info_asked:false,
            ranked:false,scoring:0,category:0,list_open:false,category_of:String::new(),list_h:None,hide_defeated:false,saved:None}
    }
    /// SetupBossChallenge: the saved boss, unless it is the live event's (that one is the event's to
    /// play: BossType 0, or 1 when the event's is 0); one the install has.
    /// Returns whether Elite was picked last, the first time (the difficulty tabs are the screen's).
    pub fn open(&mut self,root:&std::path::Path,available:&[&'static str],event:Option<&str>)->Option<bool>{
        self.picking=None;self.maps=None;self.list_open=false;
        let first=self.saved.is_none();
        if first{
            let p=crate::local_profile::get(root).boss_pick;
            // (An autotest's boss and map stay.)
            let test=std::env::var_os("RRBTD6_AUTOTEST").is_some();
            if let Some(b)=crate::boss_event::family(&p.boss).filter(|_|!test||std::env::var_os("RRBTD6_BOSS").is_none()){self.boss=b;}
            if !p.map.is_empty()&&(!test||std::env::var_os("RRBTD6_BOSS_MAP").is_none()){self.map=p.map.clone();}
            self.ranked=p.ranked;self.scoring=p.scoring.min(2);
            self.saved=Some(p);
        }
        if Some(self.boss)==event||!available.contains(&self.boss){
            self.boss=available.iter().copied().find(|b|Some(*b)!=event).unwrap_or("Bloonarius");
        }
        self.saved.as_ref().filter(|_|first).map(|p|p.elite)
    }
    /// The pick goes to the profile when it changes.
    fn save(&mut self,root:&std::path::Path,elite:bool){
        let now=crate::local_profile::BossPick{boss:self.boss.into(),map:self.map.clone(),elite,ranked:self.ranked,scoring:self.scoring};
        if self.saved.as_ref().is_some_and(|s|*s!=now){
            let _=crate::local_profile::update(root,|p|p.boss_pick=now.clone());
            self.saved=Some(now);
        }
    }
    /// GetBossChallengeRecords / DisplayBossChallengeRecords (@0x180d1d320) and the toggles under them
    /// (OnRecordsToggled): in Battle Mode this boss's records on this map, else whether it was beaten there.
    fn records(&mut self,m:&mut Node,records:&boss_records::Records,elite:bool,t:&dyn Fn(&str)->String){
        let key=boss_records::key(self.boss,elite,&self.map);
        let all=records.get(&key).copied().unwrap_or_default();
        let beaten=all.iter().any(Option::is_some);
        let panel=format!("{MODE}/RightPanel");
        let list_was_open=self.list_open;
        m.set_active(&format!("{panel}/BCRankedMode"),true);
        if !list_was_open&&m.clicked(&format!("{panel}/BCRankedMode")){self.ranked=!self.ranked;}
        m.set_active(&format!("{panel}/BCRankedMode/Tick"),self.ranked);
        m.set_active(RECORDS,self.ranked);
        m.set_active(&format!("{panel}/No Records"),!self.ranked);
        m.set_active(&format!("{panel}/No Records/BossDefeatedImage"),beaten);
        m.set_active(&format!("{panel}/No Records/BossNotDefeatedImage"),!beaten);
        if !self.ranked{self.list_open=false;return;}
        if self.category_of!=key{self.category_of=key;self.category=0;self.list_open=false;}
        // The dropdown: Best, then each number of players with a record; with one it isn't there.
        let categories=boss_records::categories(&all);
        let drop=format!("{RECORDS}/Dropdown");
        let shown=categories.len()>2;
        m.set_active(&drop,shown);
        let label=|c:usize|if c==0{t("Best")}else{t(&format!("{c}Player"))};
        if !shown||!categories.contains(&self.category){self.category=0;self.list_open=false;}
        if shown{
            // (An open TMP dropdown draws over the rest: last of the panel.)
            if let Some(p)=m.find_mut(RECORDS)&&let Some(i)=p.children.iter().position(|n|n.name=="Dropdown")&&i+1<p.children.len(){let d=p.children.remove(i);p.children.push(d);}
            if list_was_open{
                let picked=(0..categories.len()).find(|i|m.clicked(&format!("{drop}/Template/Viewport/Content/Option{i}")));
                if let Some(i)=picked{self.category=categories[i];}
                if picked.is_some()||macroquad::prelude::is_mouse_button_pressed(macroquad::prelude::MouseButton::Left){self.list_open=false;}
            }else if m.clicked(&drop){self.list_open=true;}
            // (Its caption is off in the prefab: the title Map Records stays over it.)
            let content=format!("{drop}/Template/Viewport/Content");
            if let Some(row)=m.find(&content).and_then(|n|n.children.first()).cloned()&&let Some(group)=m.find_mut(&content){
                let h=row.rt.size.y.max(1.0);
                group.rt.size.y=h*categories.len() as f32;
                group.children=categories.iter().enumerate().map(|(i,&c)|{
                    let mut n=row.clone();n.name=format!("Option{i}");n.active=true;
                    n.rt.pos.y=-(i as f32)*h;n.set_text("Item Label",&label(c));n.set_active("Item Selected",c==self.category);n
                }).collect();
                let all=group.rt.size.y;
                // (TMP_Dropdown.Show: a list shorter than the template shrinks to its items.)
                if let Some(list)=m.find_mut(&format!("{drop}/Template")){let full=*self.list_h.get_or_insert(list.rt.size.y);list.rt.size.y=full.min(all);}
            }
            m.set_active(&format!("{drop}/Template"),self.list_open);
        }
        let (r,who)=if self.category==0{boss_records::best(&all)}else{(all[self.category-1].unwrap_or_default(),[self.category;4])};
        // SetScoreFields: "-" for none.
        let n=|v:i64|if v<1{"-".to_owned()}else{crate::tower_xp::format_n0(v as f64)};
        let time=if r.time==0{"-".to_owned()}else{crate::hud::completion_time(r.time as f64/1000.0)};
        for (row,value,there,who) in [("HighestBossTier",n(r.boss_tier as i64),r.boss_tier>0,who[0]),("LeastCash",n(r.cash),r.cash>0,who[1]),
            ("LeastTiers",n(r.tiers),r.tiers>0,who[2]),("FastestTime",time,r.time>0,who[3])]{
            let path=format!("{RECORDS}/RecordsGroup/{row}");
            m.set_text(&format!("{path}/Value"),&value);
            // (playerIcons: how many players a record is from. Best leaves one player's off; one number of
            // players' own records all show it.)
            m.set_active(&format!("{path}/BestIcon"),if self.category==0{there&&who>1}else{true});
            if who>0{m.set_sprite(&format!("{path}/BestIcon"),Some(&format!("CoopBest{who}Player")));}
        }
        for (i,name) in SCORING.iter().enumerate(){
            let path=format!("{RECORDS}/RecordToggles/DisplayGroup/{name}");
            if !list_was_open&&m.clicked(&path){self.scoring=i as u8;}
            m.set_active(&format!("{path}/Highlight"),self.scoring==i as u8);
        }
    }
    /// Whether BossSelectPanel / MapSelectPanel is open.
    pub fn panels(&self)->(bool,bool){(self.picking.is_some(),self.maps.is_some())}
    /// SetupBossChallenge: the information panel shows by itself the first time (ProfileModel.seenBossChallenge).
    pub fn first_time(&mut self,root:&std::path::Path)->bool{
        if std::mem::replace(&mut self.info_asked,true)||crate::local_profile::get(root).seen_boss_challenge{return false;}
        let _=crate::local_profile::update(root,|p|p.seen_boss_challenge=true);
        true
    }
    /// Returns whether one was open.
    pub fn close_panels(&mut self)->bool{let open=self.panels()!=(false,false);self.picking=None;self.maps=None;open}
    pub fn update(&mut self,m:&mut Node,root:&std::path::Path,loc:&HashMap<String,String>,maps:&[(super::MapEntry,String)],
        available:&[&'static str],event:Option<&str>,elite:bool,scale:f32)->Option<Out>{
        let t=|k:&str|loc.get(k).cloned().unwrap_or_else(||crate::spaced(k));
        m.set_active(MODE,true);
        for path in ["EventTimer","BottomBar/StartBossEventBtn","BottomBar/StartBossEventBtnDisabled","BottomBar/RankedMode","BottomBar/Leaderboards",
            "BossModeButtons/ChallengeBtn","TopInfo/IntroPanelButton"]{m.set_active(&format!("{BASE}/{path}"),false);}
        // ToggleEventSpecificUI(false) (@0x180d22e60): the button to the event stays, with no live event
        // only its countdown to the next one (Update @0x180d23ee0: "Soon" without one).
        m.set_active(&format!("{BASE}/TopInfo/IntroPanelButtonChallenge"),true);
        m.set_active(&format!("{BASE}/BossModeButtons"),true);
        m.set_active(&format!("{BASE}/BossModeButtons/EventButton"),true);
        m.set_active(&format!("{BASE}/BossModeButtons/EventButton/EventTimer"),event.is_none());
        if event.is_none(){
            let left=super::home_events::next_boss(root).map(|at|at.saturating_sub(super::home_events::now_ms())/1000).filter(|&s|s>0);
            let left=left.map_or_else(||t("Soon"),|s|super::home_events::event_time_remaining(s,&t("day"),&t("days")));
            m.set_text(&format!("{BASE}/BossModeButtons/EventButton/EventTimer/CountdownTxt"),&left);
        }
        m.set_active(&format!("{MODE}/CouchCoop"),false);
        let records=crate::local_profile::get(root).boss_records;
        self.records(m,&records,elite,&t);
        self.save(root,elite);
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
        if let Some(tab)=self.maps{return self.choose_map(m,maps,tab,scale,&records);}
        m.set_active(MAPS,false);
        if m.clicked(&format!("{MODE}/BottomBar2/ChangeBossObject/ChangeBossBtn")){self.picking=Some(self.boss);}
        if m.clicked(&format!("{MODE}/RightPanel/Map/MapButton")){
            self.maps=Some(entry.map_or(0,|e|e.difficulty.min(3)));self.scroll=Default::default();self.maps_built=None;
        }
        if event.is_some()&&m.clicked(&format!("{BASE}/BossModeButtons/EventButton")){return Some(Out::Event);}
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
            // BossSelectButton.Update @0x180d3da70: what is left of the event.
            if Some(*boss)==event&&let Some(left)=super::home_events::detail(root,"bossBloon").and_then(|d|super::home_events::boss_time_left(&d,super::home_events::now_ms())){
                m.set_text(&format!("{path}/InEventObj/Timer/Time Remaining"),&super::home_events::event_time_remaining(left,&t("day"),&t("days")));
            }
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
        if super::boss_screen::closed_outside(m,SELECT){self.picking=None;}
        None
    }
    /// MapSelectPanel (MapSelectClicked / RecieveMapInfo @0x180d21080): the maps of one difficulty,
    /// with the previous / next difficulty buttons; a map picks it. DefeatedIcons and Hide Defeated:
    /// CheckIfMapDefeated / FilterDefeated (@0x180d535c0 / @0x180d53760).
    fn choose_map(&mut self,m:&mut Node,maps:&[(super::MapEntry,String)],tab:usize,scale:f32,records:&boss_records::Records)->Option<Out>{
        m.set_active(MAPS,true);
        // (Nothing in the game shows AllMapsDefeated: MapSelectPanel has no field for it.)
        for path in ["AllMapsDefeated","JewelBar/HideDefeated"]{m.set_active(&format!("{MAPS}/{path}"),false);}
        let hide=format!("{MAPS}/BottomBar/HideDefeated ");
        m.set_active(&hide,true);
        if m.clicked(&hide){self.hide_defeated=!self.hide_defeated;self.scroll=Default::default();self.maps_built=None;}
        m.set_active(&format!("{hide}/Slash"),self.hide_defeated);
        let beaten=|e:&super::MapEntry|boss_records::defeated(records,self.boss,&e.id);
        let list:Vec<&super::MapEntry>=maps.iter().map(|(e,_)|e).filter(|e|e.difficulty.min(3)==tab&&!e.browser&&(!self.hide_defeated||beaten(e)==(false,false))).collect();
        if self.maps_built!=Some(tab)&&let Some(template)=m.find(&format!("{MAPS}/MapDisplayPrefab")).cloned()
            &&let Some(content)=m.find_mut(MAP_GRID){
            if self.origin.is_none(){self.origin=Some(content.rt.pos);}
            content.children=list.iter().map(|e|{let mut d=template.clone();d.name=format!("Map_{}",e.id);d.active=true;
                let (normal,elite)=beaten(e);d.set_active("DefeatedIcons/Normal",normal);d.set_active("DefeatedIcons/Elite",elite);d}).collect();
            self.maps_built=Some(tab);
        }
        for e in &list{m.set_sprite(&format!("{MAP_GRID}/Map_{}/MapImage",e.id),e.sprite.as_deref());}
        for (i,name) in TABS.iter().enumerate(){
            let path=format!("{MAPS}/BottomBar/MapDifficulties/{name}");
            m.set_active(&format!("{path}/BgSelectedGlow"),i==tab);
            if m.clicked(&path){self.maps=Some(i);self.scroll=Default::default();}
        }
        // (InputModeActive standardActive 0, gamepadActive 1.)
        for b in ["PrevDifficultyBtn","NextDifficultyBtn"]{m.set_active(&format!("{MAPS}/BottomBar/{b}"),crate::controller::watching());}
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
