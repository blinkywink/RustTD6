//! Original CoopManager prefab; connection state stays outside the UI tree.
use super::*;
const BUTTON:&str="SliderPanel/CoopButton";
const GROUP:&str="SliderPanel/SliderGroup";
const PLAYERS:&str="SliderPanel/SliderGroup/PlayerSlider/Players";
const SORTER:&str="SliderPanel/SliderGroup/EmoteSliderPanel/Emotics/Mask/EmoticSorter";
/// An emote (game/emotes.json): its id, Trophy Store item and how long it shows; a full-screen
/// one's effect (in the world, not on the canvas).
struct EmoteDef{id:String,item:String,duration:f32,effect:Option<String>}
pub(super) struct CoopHud{tree:Option<Node>,open:bool,active:bool,runtime:serde_json::Value,changed:Option<f64>,
    /// Trophy Store emotes (EmotesManager): the canvas emotes, the panel's state and scroll, the
    /// one each player shows (id, since) and the loaded displays / buttons (with animations).
    emotes:Vec<EmoteDef>,emotes_open:bool,emote_scroll:f32,shown:[Option<(String,f64)>;4],
    emote_nodes:std::collections::HashMap<String,Option<(Node,serde_json::Value)>>,buttons:std::collections::HashMap<String,Option<Node>>,dir:std::path::PathBuf,
    /// Players whose emotes are muted here (CoopInGamePlayerPanel.MuteButtonClicked), and the
    /// disconnected player being asked about removing (RemoveClicked's popup).
    /// The round button and the open slider are off the map (`away`), and since when.
    button_away:(bool,Option<f64>),slider_away:bool,
    muted:[bool;4],removing:Option<u8>,built_emotes:Vec<String>,
    /// Floating banner (UiCoopManager.RecievedDisplayMessage -> CoopMessageboardText).
    board:Option<(u8,String,f64)>,
    asks:CashAsks,
    /// CashRequestIndicator as the reminder shows it beside the button.
    reminder:Option<Node>}
/// The others' cash requests (CoopPlayerSliderPanel.ReceivedNotification @0x180d7faf0): the asker's row
/// and, until the panel is opened, the button's notice and glow; with the panel closed a reminder follows
/// after MoneyReminderTimer(30). A muted player's shows nothing.
#[derive(Default)]
struct CashAsks{last:[Option<u64>;4],row:[bool;4],unseen:bool,since:Option<f64>}
/// MoneyReminderTimer's argument, seconds.
const REMINDER_SECS:f64=30.0;
impl CashAsks{
    fn update(&mut self,requests:&[Option<u64>;4],me:u8,muted:&[bool;4],open:bool,was_open:bool,now:f64){
        for p in 0..4{
            if requests[p]!=self.last[p]{
                self.last[p]=requests[p];
                if requests[p].is_some()&&p!=me as usize&&!muted[p]{
                    self.row[p]=true;
                    if !open{self.unseen=true;self.since.get_or_insert(now);}
                }
            }
            if requests[p].is_none()||muted[p]{self.row[p]=false;}
        }
        // Opening the panel clears the button's notice and the reminder (MoneyReminderDisable @0x180d7f180);
        // the rows' notices stay while it is open.
        if was_open&&!open{self.row=[false;4];}
        if open||self.row==[false;4]{self.unseen=false;self.since=None;}
    }
    fn reminding(&self,now:f64)->bool{self.since.is_some_and(|t|now-t>=REMINDER_SECS)}
}
impl CoopHud{
    pub fn load(dir:&Path)->Self{
        let mut tree=Node::load(&dir.join("CoopManager.json"));
        if let Some(n)=&mut tree{
            for p in ["AreaIdicators","EmoteManager","CoopPopups","SliderPanel/CoopButton/ButtonGlow","SliderPanel/CoopButton/Notice"]{n.set_active(p,false);}
            n.set_active(&format!("{GROUP}/EmoteSliderPanel"),false);
            n.set_active(&format!("{GROUP}/PlayerSlider/CashRequestIndicator"),false);
            if let Some(sp)=n.find_mut("SliderPanel"){sp.clip=true;}
            if let Some(mask)=n.find_mut(&format!("{GROUP}/EmoteSliderPanel/Emotics/Mask")){mask.clip=true;}
        }
        let mut runtime:serde_json::Value=std::fs::read_to_string(dir.join("../runtime/CoopManager.json")).ok().and_then(|s|serde_json::from_str(&s).ok()).unwrap_or_default();
        for animator in runtime["animators"].as_array_mut().into_iter().flatten(){
            for clip in animator["clips"].as_array_mut().into_iter().flatten(){
                for binding in clip["bindings"].as_array_mut().into_iter().flatten(){
                    if let Some(path)=binding["path"].as_str().and_then(|p|p.strip_prefix("CoopManager/")){binding["path"]=path.to_owned().into();}
                }
            }
        }
        let emotes=std::fs::read_to_string(dir.join("../../game/emotes.json")).ok().and_then(|s|serde_json::from_str::<Vec<serde_json::Value>>(&s).ok()).unwrap_or_default()
            .iter().filter_map(|e|Some(EmoteDef{id:e["id"].as_str()?.to_owned(),item:e["item"].as_str()?.to_owned(),duration:e["duration"].as_f64().unwrap_or(4.0) as f32,effect:e["effect"].as_str().map(str::to_owned)})).collect();
        Self{tree,open:std::env::var("RRBTD6_COOP_PANEL").is_ok_and(|v|v!="closed"),active:false,runtime,changed:None,emotes,emotes_open:false,emote_scroll:0.0,
            shown:Default::default(),emote_nodes:Default::default(),buttons:Default::default(),dir:dir.to_owned(),button_away:(false,None),slider_away:false,muted:[false;4],removing:None,built_emotes:Vec::new(),board:None,asks:Default::default(),reminder:None}
    }
    pub fn blocks(&self,p:Vec2)->bool{
        self.active&&(self.removing.is_some()||(crate::hud::Hud::layout().map.contains(p)&&
            self.tree.as_ref().is_some_and(|n|n.rect("SliderPanel/CoopButton/Button").is_some_and(|r|r.contains(p))||
                (self.open&&!self.slider_away&&n.rect(GROUP).is_some_and(|r|r.contains(p))))))
    }
    /// An emote display (ui/prefabs/Emote_<id>.json) and its animations, binding paths made relative
    /// to it (as the CoopManager's), loaded once.
    fn emote_node(nodes:&mut std::collections::HashMap<String,Option<(Node,serde_json::Value)>>,dir:&std::path::Path,id:&str)->Option<(Node,serde_json::Value)>{
        nodes.entry(id.to_owned()).or_insert_with(||{
            let node=Node::load(&dir.join(format!("Emote_{id}.json")))?;
            let mut runtime:serde_json::Value=std::fs::read_to_string(dir.join(format!("../runtime/Emote_{id}.json"))).ok().and_then(|s|serde_json::from_str(&s).ok()).unwrap_or_default();
            let prefix=format!("{}/",node.name);
            for animator in runtime["animators"].as_array_mut().into_iter().flatten(){
                for clip in animator["clips"].as_array_mut().into_iter().flatten(){
                    for binding in clip["bindings"].as_array_mut().into_iter().flatten(){
                        if let Some(path)=binding["path"].as_str().and_then(|p|p.strip_prefix(&prefix)){binding["path"]=path.to_owned().into();}
                    }
                }
            }
            Some((node,runtime))
        }).clone()
    }
}
impl Hud{
    /// EmotesManager.ReceiveMessage: player `slot` sent emote `id`; it replaces what they showed.
    /// A full-screen emote's effect and how long it shows, for the world to play.
    pub fn coop_emote(&mut self,slot:u8,id:&str)->Option<(String,f32)>{
        let e=self.coop.emotes.iter().find(|e|e.id==id).filter(|_|(slot as usize)<4)?;
        self.coop.shown[slot as usize]=Some((id.to_owned(),get_time()));
        e.effect.clone().map(|fx|(fx,e.duration))
    }
    /// Whether player `slot` is muted here (their cash requests make no sound either).
    pub fn coop_muted(&self,slot:u8)->bool{self.coop.muted.get(slot as usize).copied().unwrap_or(false)}
    /// UiCoopManager.RecievedDisplayMessage: floats `text` with `slot`'s icon via CoopMessageboardText.
    pub fn coop_message(&mut self,slot:u8,text:&str){
        if (slot as usize)<4&&!text.is_empty(){self.coop.board=Some((slot,text.to_owned(),get_time()));}
    }
    pub fn coop_blocks(&self,p:Vec2)->bool{self.coop_notice.is_open()||!self.mode_popup.is_open()&&!self.powers.covers(p)&&self.coop.blocks(p)}
    /// Co-op's part of the HUD: players, donations, cash requests, who is away.
    pub fn draw_coop(&mut self,game:&Game,setup:Option<&rrbtd6_coop::MatchStart>,slot:u8,requests:Option<&[Option<u64>;4]>,frame:u64,away:&[u8],host:u8,placing:bool,out:&mut Vec<Action>){
        self.coop.active=setup.is_some();let Some(setup)=setup else{self.coop.asks=Default::default();return;};
        let Some(n)=&mut self.coop.tree else{return;};
        let l=Self::layout();let s=l.scale;
        let mut map=R{min:l.map.point()/s,size:l.map.size()/s};
        if l.bottom && let Some(tray)=self.powers.tray_area {
            // Keep the player slider and its hit targets beside the tray as it moves.
            map.size.x=map.size.x.min(tray.min.x-map.min.x-20.0);
        }
        // The game slides the button away while a tower is placed (UiCoopManager.OnEnterTowerPlacementMode
        // @0x180daa600: buttonAnimator VisibilityState 1, back to 0 @0x180daa650). Ours goes from under the
        // upgrade panel too, and so does the open slider (DEVIATIONS.md, Co-op); both come back when it closes.
        let panels:Vec<R>=["Ratio/Scaler/BG1",INFO].iter().filter(|_|self.tsm.active).filter_map(|p|self.tsm.active_node(p))
            .map(|p|R{min:p.screen.point()/s,size:p.screen.size()/s}).collect();
        let covered=|of:&str|resting(n,of,map).is_some_and(|r|panels.iter().any(|p|overlap(r,*p)));
        let (button_away,slider_away)=(placing||covered(BUTTON),covered(GROUP));
        if button_away!=self.coop.button_away.0{self.coop.button_away=(button_away,Some(get_time()));}
        if slider_away!=self.coop.slider_away{self.coop.slider_away=slider_away;if self.coop.open{self.coop.changed=Some(get_time());}}
        let was_open=self.coop.open;
        if !button_away&&n.clicked("SliderPanel/CoopButton/Button"){
            crate::ui_sound::play("MenuManager.buttonClickSound",1.0,"CoopManager.CoopButton");
            self.coop.open= !self.coop.open;
        }
        if self.coop.open&&!slider_away&&n.clicked(&format!("{GROUP}/CloseButton")){
            crate::ui_sound::play("MenuManager.buttonClickSound",1.0,"CoopManager.CloseButton");
            self.coop.open=false;
        }
        if was_open!=self.coop.open{self.coop.changed=Some(get_time());}
        if self.coop.open&&!was_open&&self.tsm.active{out.push(Action::Close);}
        let slider=self.coop.open&&!slider_away;
        let now=get_time();
        self.coop.asks.update(requests.unwrap_or(&[None;4]),slot,&self.coop.muted,self.coop.open,was_open,now);
        n.set_active("SliderPanel/CoopButton/Notice",self.coop.asks.unseen);
        n.set_active("SliderPanel/CoopButton/ButtonGlow",self.coop.asks.unseen);
        // The reminder: the game's cash-request bubble with its jiggle, beside the button. (Where the game
        // puts it with the panel closed isn't read: ours is left of the button, looping.)
        const INDICATOR:&str="SliderPanel/SliderGroup/PlayerSlider/CashRequestIndicator";
        if self.coop.asks.reminding(now)&&!button_away{
            if self.coop.reminder.is_none(){self.coop.reminder=n.find(INDICATOR).cloned();}
            let jiggle=((now-self.coop.asks.since.unwrap_or(now)-REMINDER_SECS)%(5.0/3.0)) as f32;
            if let Some(bubble)=&self.coop.reminder{
                let mut bubble=bubble.clone();bubble.name="CashReminder".into();bubble.active=true;
                if let Some(source)=n.find_mut(INDICATOR){source.active=true;}
                crate::frontend::apply_animation(n,&self.coop.runtime,"RequestCashJiggle","RequestCashJiggle",Some(jiggle));
                if let Some(source)=n.find_mut(INDICATOR){bubble.rt=source.rt.clone();source.active=false;}
                bubble.rt.pivot=vec2(1.0,0.5);bubble.rt.pos=vec2(-175.0,0.0);
                if let Some(button)=n.find_mut(BUTTON){
                    button.children.retain(|c|c.name!="CashReminder");button.children.push(bubble);
                }
            }
        }else if let Some(button)=n.find_mut(BUTTON){button.children.retain(|c|c.name!="CashReminder");}
        n.set_active(GROUP,slider);
        let since=self.coop.button_away.1.map(|t|(get_time()-t) as f32);
        if crate::frontend::apply_animation(n,&self.coop.runtime,"CoopButtonVisiblity",if button_away{"CoopButtonVisibiltyHide"}else{"CoopButtonVisibiltyShow"},since){self.coop.button_away.1=None;}
        let elapsed=self.coop.changed.map(|t|(get_time()-t) as f32);
        if crate::frontend::apply_animation(n,&self.coop.runtime,"CoopPlayersSlideOut",if slider{"4PSlideOutOpen"}else{"4PSlideOutClose"},elapsed){self.coop.changed=None;}
        let cash=game.coop_wallets.as_ref().map(|w|w.balances).unwrap_or([0.0;4]);
        let amount=rrbtd6_coop::economy::donation_amount(cash[slot as usize]);
        let interact_players=slider&&!self.coop.emotes_open&&self.coop.removing.is_none();
        for player in 0..4u8{
            let path=format!("{PLAYERS}/Player{}Info",player+1);
            let entry=setup.room.players.iter().find(|p|p.slot==player);
            n.set_active(&path,entry.is_some()&&player!=slot);let Some(entry)=entry else{continue;};
            n.set_text(&format!("{path}/PlayerName"),&entry.name);
            n.set_sprite(&format!("{path}/PlayerId"),Some(&format!("CoopPlayer{}Icon",player+1)));
            // ShowHost: whoever hosts now. The mute button hides this player's emotes here.
            n.set_active(&format!("{path}/IsHost"),player==host);
            n.set_active(&format!("{path}/MonkeysRemaining"),false);
            let mute=format!("{path}/MuteButton");
            if interact_players&&n.clicked(&mute){
                crate::ui_sound::play("MenuManager.buttonClickSound",1.0,"CoopPlayerSliderPanel.MuteButton");
                self.coop.muted[player as usize]^=true;
            }
            n.set_active(&format!("{mute}/On"),!self.coop.muted[player as usize]);n.set_active(&format!("{mute}/Off"),self.coop.muted[player as usize]);
            // PlayerDisconnected: "Disconnected" with Remove in place of the cash details.
            let gone=away.contains(&player);
            n.set_active(&format!("{path}/CoopDisconnectedPanel"),gone);
            n.set_active(&format!("{path}/CoopActiveDetail"),!gone);
            if gone&&interact_players&&n.clicked(&format!("{path}/CoopDisconnectedPanel/RemoveButton")){
                crate::ui_sound::play("MenuManager.buttonClickSound",1.0,"CoopPlayerSliderPanel.RemoveButton");
                self.coop.removing=Some(player);
                let title = self.menus.loc.get("RemovePlayer").map(String::as_str).unwrap_or("Remove Player");
                let body = self.menus.loc.get("ConfirmKickPlayer").map(String::as_str).unwrap_or("Are you sure you want to remove {0}?").replace("{0}", &entry.name);
                let yes = self.menus.loc.get("Remove").map(String::as_str).unwrap_or("Remove");
                let no = self.menus.loc.get("Cancel").map(String::as_str).unwrap_or("Cancel");
                self.remove.ask(title, &body, yes, no);
            }
            let detail=format!("{path}/CoopActiveDetail");
            n.set_text(&format!("{detail}/GoldAmountDetail/Amount"),&money(cash[player as usize]));
            let give=format!("{detail}/GoldGiveBtn");
            let give_lbl = self.menus.loc.get("CoopGiveCashText").map(String::as_str).unwrap_or("Give");
            n.set_active(&give,player!=slot);n.set_text(&format!("{give}/Txt"),&format!("{give_lbl} {}",money(amount)));
            n.set_active(&format!("{detail}/Notice"),self.coop.asks.row[player as usize]);
            if interact_players&&!gone&&player!=slot&&amount>0.0&&n.clicked(&give){out.push(Action::Coop(rrbtd6_coop::Action::Donate{to:player,amount}));}
        }
        let request=format!("{PLAYERS}/RequestActionButton/Button");
        let req_lbl = self.menus.loc.get("Request").map(String::as_str).unwrap_or("Request $");
        n.set_text(&format!("{request}/Txt"),req_lbl);
        // CoopPlayerSliderPanel.AnimateIn @0x180d7e6a0: the request button is off in Deflation.
        let can_ask=!deflation(&game.mode_name);
        n.set_interactable(&request,can_ask);
        n.set_img_gray(&request,!can_ask);n.set_img_gray(&format!("{request}/Icon"),!can_ask);
        if interact_players&&can_ask&&n.clicked(&request){
            crate::ui_sound::play("MenuManager.buttonClickSound",1.0,"CoopPlayerSliderPanel.RequestCash");
            out.push(Action::Coop(rrbtd6_coop::Action::RequestCash));
        }
        // Emotes (EmotesManager): the emote button opens the panel of the player's bought, enabled
        // emotes (GetAllPurchasedEmotes(enabledOnly)); one clicked is sent to everyone.
        let owned:Vec<String>={
            let enabled=crate::local_profile::enabled_trophy_items(&self.coop.dir.join("../.."));
            self.coop.emotes.iter().filter(|e|enabled.is_empty()||enabled.contains(&e.item)).map(|e|e.id.clone()).collect()
        };
        let emotic=format!("{GROUP}/EmoticButton");
        let players_btn=format!("{GROUP}/PlayersButton");
        let show_tabs=slider&&!owned.is_empty();
        if show_tabs&&self.coop.removing.is_none(){
            if n.clicked(&players_btn){
                crate::ui_sound::play("MenuManager.buttonClickSound",1.0,"CoopManager.PlayersButton");
                self.coop.emotes_open=false;
            }
            if n.clicked(&emotic){
                crate::ui_sound::play("MenuManager.buttonClickSound",1.0,"CoopManager.EmoticButton");
                self.coop.emotes_open= !self.coop.emotes_open;
                self.coop.emote_scroll=0.0;
            }
        }
        if !self.coop.open||owned.is_empty(){self.coop.emotes_open=false;}
        sync_slider_tabs(n,show_tabs,self.coop.emotes_open);
        if self.coop.emotes_open&&slider{
            // Check clicks BEFORE updating sorter.children so last frame's laid-out screen rects
            // stay intact, and only rebuild sorter.children when the owned emote list changes.
            if self.coop.removing.is_none(){
                for id in &owned{
                    if n.clicked(&format!("{SORTER}/{id}")){
                        crate::ui_sound::play("MenuManager.buttonClickSound",1.0,"EmotesManager.SendEmote");
                        out.push(Action::Coop(rrbtd6_coop::Action::Emote{id:id.clone()}));
                        self.coop.emotes_open=false;
                        break;
                    }
                }
            }
            sync_emote_buttons(&mut self.coop.buttons,&mut self.coop.built_emotes,&self.coop.dir,n,&owned);
            let over_mask=n.in_view(&format!("{GROUP}/EmoteSliderPanel/Emotics/Mask"),mouse_position().into());
            let rows=owned.len().div_ceil(3) as f32;
            if let Some(sorter)=n.find_mut(SORTER){
                // Three to a row (the grid's constraint); the panel scrolls with the wheel.
                let max=(25.0+rows*260.0-1495.0).max(0.0);
                if over_mask{self.coop.emote_scroll=(self.coop.emote_scroll-crate::hud::wheel_notches()*60.0).clamp(0.0,max);}
                sorter.rt.pos.y=self.coop.emote_scroll;
            }
        }else if !self.coop.emotes_open{
            self.coop.built_emotes.clear();
        }
        // Each player's emote at their spot (EmotePlayerUi.ShowEmote), animated, for its
        // displayDuration.
        n.set_active("EmoteManager",true);
        n.set_active("EmoteManager/FreeForAllEmotePositions",false);
        for player in 0..4usize{
            let spot=format!("EmoteManager/EmotePlayerIconPositions/P{}",player+1);
            n.set_active(&format!("{spot}/PlayerIcon"),false);
            let showing=self.coop.shown[player].clone().filter(|_|!self.coop.muted[player]).filter(|(id,at)|self.coop.emotes.iter().find(|e|e.id==*id).is_some_and(|e|((get_time()-at) as f32)<e.duration));
            if showing.is_none(){self.coop.shown[player]=None;}
            let node=showing.as_ref().and_then(|(id,at)|{
                let (mut e,runtime)=CoopHud::emote_node(&mut self.coop.emote_nodes,&self.coop.dir,id)?;
                let elapsed=(get_time()-at) as f32;
                for animator in runtime["animators"].as_array().into_iter().flatten(){
                    let (Some(controller),Some(clip))=(animator["controller"].as_str(),animator["clips"][0]["name"].as_str()) else{continue};
                    let (start,stop)=(animator["clips"][0]["start"].as_f64().unwrap_or(0.0) as f32,animator["clips"][0]["stop"].as_f64().unwrap_or(0.0) as f32);
                    let t=if animator["clips"][0]["loop"]==true&&stop>start{elapsed%(stop-start)}else{elapsed};
                    crate::frontend::apply_animation(&mut e,&runtime,controller,clip,Some(t));
                }
                Some(e)
            });
            if let Some(pos)=n.find_mut(&format!("{spot}/EmotePosition")){pos.children=node.into_iter().collect();}
        }
        // Floating messageboard banner (UiCoopManager.RecievedDisplayMessage -> MessageboardTextFloat).
        let show_board=if let Some((bslot,msg,since))=self.coop.board.clone(){
            let elapsed=(get_time()-since) as f32;
            sync_messageboard(n,bslot,&msg,true);
            if crate::frontend::apply_animation(n,&self.coop.runtime,"MessageboardTextFloat","MessageboardTextFloat",Some(elapsed)){
                self.coop.board=None;
                sync_messageboard(n,0,"",false);
                false
            }else{true}
        }else{
            sync_messageboard(n,0,"",false);
            false
        };
        let _=show_board;
        let canvas=vec2(screen_width()/s,screen_height()/s);
        let mut ctx=Ctx{sprites:&mut self.sprites,fonts:&self.fonts,scale:s,canvas_h:canvas.y,clip:Some(l.map)};
        draw_tree(n,map,&mut ctx);
        // RemoveClicked's popup: Remove sends RunRemovePlayer's action; a player back meanwhile stays.
        if let Some(player)=self.coop.removing{
            match self.remove.draw(map,&mut ctx){
                Some(crate::rejoin_popup::RejoinChoice::Rejoin)=>{
                    if away.contains(&player){out.push(Action::Coop(rrbtd6_coop::Action::Remove{slot:player}));}
                    self.coop.removing=None;
                },
                Some(crate::rejoin_popup::RejoinChoice::No)=>{self.coop.removing=None;},
                None=>{},
            }
        }
    }
}

fn deflation(mode_name:&str)->bool{mode_name.ends_with("Deflation")}

/// Where the button or the slider lies on the map when it's in (both hang from its top right corner), in
/// canvas units, whatever its slide has done to it by now.
fn resting(n:&Node,of:&str,map:R)->Option<R>{
    let rt=&n.find(of)?.rt;
    let x=if of==GROUP{-349.0}else{-33.0};
    let min=vec2(map.min.x+map.size.x+x-rt.pivot.x*rt.size.x,map.min.y-rt.pos.y-(1.0-rt.pivot.y)*rt.size.y);
    let end=(min+rt.size).min(map.min+map.size);
    Some(R{min,size:end-min})
}
fn overlap(a:R,b:R)->bool{
    a.min.x<b.min.x+b.size.x&&b.min.x<a.min.x+a.size.x&&a.min.y<b.min.y+b.size.y&&b.min.y<a.min.y+a.size.y
}

/// PlayerSlider and EmoteSliderPanel share `[1180, 1800]`; keep them mutually exclusive so
/// clicks on emotes cannot fall through to Give/Request underneath.
fn sync_slider_tabs(n:&mut Node,show_tabs:bool,emotes_open:bool){
    let emotic=format!("{GROUP}/EmoticButton");
    let players=format!("{GROUP}/PlayersButton");
    n.set_active(&emotic,show_tabs);
    n.set_active(&players,show_tabs);
    n.set_active(&format!("{GROUP}/PlayerSlider"),!emotes_open);
    n.set_active(&format!("{GROUP}/EmoteSliderPanel"),emotes_open);
    n.set_active(&format!("{players}/Active"),!emotes_open);
    n.set_active(&format!("{players}/InActive"),emotes_open);
    n.set_active(&format!("{emotic}/Active"),emotes_open);
    n.set_active(&format!("{emotic}/InActive"),!emotes_open);
}

fn sync_messageboard(n:&mut Node,slot:u8,msg:&str,active:bool){
    n.set_active("CoopPopups",active);
    n.set_active("CoopPopups/CoopMessageboardText",active);
    if active{
        let anim="CoopPopups/CoopMessageboardText/Container/Animation";
        n.set_sprite(&format!("{anim}/PlayerIcon"),Some(&format!("CoopPlayer{}Icon",slot+1)));
        n.set_text(&format!("{anim}/Text"),msg);
    }
}

fn sync_emote_buttons(
    buttons:&mut std::collections::HashMap<String,Option<Node>>,
    built:&mut Vec<String>,
    dir:&Path,
    n:&mut Node,
    owned:&[String],
){
    if built.as_slice()==owned{return;}
    let nodes:Vec<Node>=owned.iter().filter_map(|id|{
        buttons.entry(id.clone()).or_insert_with(||Node::load(&dir.join(format!("EmoteButton_{id}.json")))).clone().map(|mut b|{b.name=id.clone();b.active=true;b})
    }).collect();
    if let Some(sorter)=n.find_mut(SORTER){sorter.children=nodes;}
    *built=owned.to_vec();
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_cash_request_shows_until_the_panel_is_opened_and_a_muted_players_not_at_all() {
        let mut asks = CashAsks::default();
        let none = [false; 4];
        asks.update(&[None, Some(5), None, None], 0, &[false, true, false, false], false, false, 0.0);
        assert!(!asks.unseen && asks.row == [false; 4], "muted");
        asks.update(&[Some(9), None, None, None], 0, &none, false, false, 0.0);
        assert!(!asks.unseen, "our own");
        asks.update(&[Some(9), Some(10), None, None], 0, &none, false, false, 1.0);
        assert!(asks.unseen && asks.row[1]);
        assert!(!asks.reminding(30.0) && asks.reminding(31.0));
        asks.update(&[Some(9), Some(10), None, None], 0, &none, true, false, 40.0);
        assert!(!asks.unseen && !asks.reminding(100.0) && asks.row[1], "opened: the row still says who");
        asks.update(&[Some(9), Some(10), None, None], 0, &none, false, true, 41.0);
        assert!(asks.row == [false; 4] && !asks.unseen);
    }

    #[test]
    fn slider_tabs_hide_players_when_emotes_open_and_preserve_sorter_rects() {
        let mut root = Node::from_json(&json!({
            "name": "CoopManager", "active": true, "children": [{
                "name": "SliderPanel", "active": true, "children": [{
                    "name": "SliderGroup", "active": true, "children": [
                        {"name": "PlayerSlider", "active": true, "children": []},
                        {"name": "EmoteSliderPanel", "active": false, "children": [{
                            "name": "Emotics", "active": true, "children": [{
                                "name": "Mask", "active": true, "children": [{
                                    "name": "EmoticSorter", "active": true, "children": []
                                }]
                            }]
                        }]},
                        {"name": "EmoticButton", "active": true, "children": [{"name": "InActive", "active": true}, {"name": "Active", "active": false}]},
                        {"name": "PlayersButton", "active": false, "children": [{"name": "InActive", "active": false}, {"name": "Active", "active": true}]}
                    ]
                }]
            }]
        }));
        sync_slider_tabs(&mut root, true, true);
        assert!(root.rect(&format!("{GROUP}/PlayersButton")).is_some());
        assert!(root.rect(&format!("{GROUP}/PlayerSlider")).is_none());
        assert!(root.rect(&format!("{GROUP}/EmoteSliderPanel")).is_some());
        let mut buttons=[(String::from("E1"),Some(Node::from_json(&json!({"name":"E1","active":true}))))].into_iter().collect();
        let mut built=Vec::new();
        let owned=vec!["E1".to_string()];
        sync_emote_buttons(&mut buttons,&mut built,std::path::Path::new(""),&mut root,&owned);
        if let Some(btn)=root.find_mut(&format!("{SORTER}/E1")){btn.screen=Rect::new(10.0,20.0,80.0,80.0);}
        // Next frame with the same owned emotes preserves the laid-out screen rect for click hit testing.
        sync_emote_buttons(&mut buttons,&mut built,std::path::Path::new(""),&mut root,&owned);
        assert_eq!(root.rect(&format!("{SORTER}/E1")), Some(Rect::new(10.0, 20.0, 80.0, 80.0)));
        sync_slider_tabs(&mut root, true, false);
        assert!(root.rect(&format!("{GROUP}/PlayerSlider")).is_some());
        assert!(root.rect(&format!("{GROUP}/EmoteSliderPanel")).is_none());
    }

    #[test]
    fn an_upgrade_panel_on_the_right_covers_the_button_and_one_on_the_left_neither() {
        let part = |name: &str, x: f32, y: f32, size: [f32; 2], pivot: [f32; 2]| json!({"name": name, "active": true,
            "rect": {"anchor_min": [1.0, 1.0], "anchor_max": [1.0, 1.0], "pos": [x, y], "size": size, "pivot": pivot, "scale": [1.0, 1.0], "rot_z": 0.0}});
        // (CoopManager.json's own numbers; the button slid out, which must not matter.)
        let root = Node::from_json(&json!({"name": "CoopManager", "active": true, "children": [{"name": "SliderPanel", "active": true, "children": [
            part("CoopButton", 817.0, -511.0, [256.0, 256.0], [1.0, 0.5]), part("SliderGroup", 2200.0, -1306.2, [1180.0, 2192.0], [0.5, 0.5])]}]}));
        let map = R { min: vec2(50.0, 0.0), size: vec2(3230.0, 2160.0) };
        let (button, slider) = (resting(&root, BUTTON, map).unwrap(), resting(&root, GROUP, map).unwrap());
        assert_eq!((button.min, button.size), (vec2(2991.0, 383.0), vec2(256.0, 256.0)));
        assert_eq!((slider.min.x, slider.min.x + slider.size.x), (2341.0, 3280.0), "cut at the map's edge");
        let right = R { min: vec2(2500.0, 120.0), size: vec2(760.0, 1780.0) };
        let left = R { min: vec2(60.0, 120.0), size: vec2(760.0, 1780.0) };
        assert!(overlap(button, right) && overlap(slider, right));
        assert!(!overlap(button, left) && !overlap(slider, left));
    }

    #[test]
    fn messageboard_sets_player_icon_and_text_and_toggles_popups() {
        let mut root = Node::from_json(&json!({
            "name": "CoopManager", "active": true, "children": [{
                "name": "CoopPopups", "active": false, "children": [{
                    "name": "CoopMessageboardText", "active": false, "children": [{
                        "name": "Container", "active": true, "children": [{
                            "name": "Animation", "active": true, "children": [
                                {"name": "PlayerIcon", "active": true, "comps": [{"type": "Image", "enabled": true, "sprite": "CoopPlayer1Icon"}]},
                                {"name": "Text", "active": true, "comps": [{"type": "TextMeshProUGUI", "enabled": true, "m_text": ""}]}
                            ]
                        }]
                    }]
                }]
            }]
        }));
        sync_messageboard(&mut root, 2, "+$250", true);
        let anim = "CoopPopups/CoopMessageboardText/Container/Animation";
        assert!(root.rect("CoopPopups/CoopMessageboardText").is_some());
        assert_eq!(root.find(&format!("{anim}/PlayerIcon")).and_then(|n| n.img.as_ref()).and_then(|i| i.sprite.as_deref()), Some("CoopPlayer3Icon"));
        assert_eq!(root.find(&format!("{anim}/Text")).and_then(|n| n.txt.as_ref()).map(|t| t.text.as_str()), Some("+$250"));
        sync_messageboard(&mut root, 0, "", false);
        assert!(root.rect("CoopPopups").is_none());
    }
}
