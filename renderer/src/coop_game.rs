//! Simulation adapter for private co-op. Uses stable tower IDs, never UI indices.
//! Income and costs use per-player wallets; the HUD receives a local projection.
use crate::game::{Game,TargetMode};
use rrbtd6_coop::{Action,Frame,TowerChange,MAX_PLAYERS,STEPS_PER_FRAME};
use std::collections::BTreeMap;

const TARGETS:[TargetMode;25]=[
    TargetMode::First,TargetMode::Last,TargetMode::Close,TargetMode::Strong,
    TargetMode::Pointer,TargetMode::Point,TargetMode::Pursuit,TargetMode::Circle,
    TargetMode::FigureEight,TargetMode::Infinite,TargetMode::Centered,TargetMode::Track,
    TargetMode::CloseTrack,TargetMode::SmartTrack,TargetMode::AutoTrack,TargetMode::Submerge,
    TargetMode::Elite,TargetMode::Patrol,TargetMode::SniperParagon,
    TargetMode::Independent,TargetMode::DivideAndConquer,TargetMode::ZoneDefense,
    TargetMode::AmbushPoints,TargetMode::NoAmbushPoints,TargetMode::Wingmonkey,
];
pub fn target_code(mode:TargetMode)->u8{TARGETS.iter().position(|&m|m==mode).unwrap_or(0) as u8}
pub fn target_from_code(code:u8)->Option<TargetMode>{TARGETS.get(code as usize).copied()}

#[derive(rrbtd6_snap::Snap)]
#[snap(marks)]
pub struct Replica{
    slots:Vec<u8>,pub owners:BTreeMap<u64,u8>,pointers:[Option<[f32;2]>;MAX_PLAYERS],
    sequences:[u64;MAX_PLAYERS],pub frame:u64,
    pub speed:u8,
    /// Each player's own autoplay switch, and who the match was last told is disconnected (Action::Away):
    /// rounds start by themselves while any connected player's is on (`autoplay_on`).
    pub autoplay:[bool;MAX_PLAYERS],pub away:[bool;MAX_PLAYERS],
    /// Restarts (false) and Continues (true) applied (presser, which), for the others' popups.
    pub resumed:Vec<(u8,bool)>,
    remaining:u8,
    pub placed:Vec<(u8,u64)>,
    pub requests:[Option<u64>;MAX_PLAYERS],
    /// Cash donations executed (from, to, amount) and cash requests (slot) for UI sounds.
    pub donations:Vec<(u8,u8,f64)>,
    pub cash_requests:Vec<u8>,
    /// Each player's lobby hero (Simulation.StockStandardTowerInventory(inventory, playerHero):
    /// their own inventory holds only their hero, one of it; two players may pick the same one).
    pub heroes:[Option<String>;MAX_PLAYERS],
    /// The Powers' behaviours (game/powers.json), by id, for Action::Power.
    #[snap(local = "from the game's data")]
    pub powers:BTreeMap<String,serde_json::Value>,
    /// Continues applied (player, Monkey Money price), for the presser's own profile to pay
    /// (UnityToSimulation.ContinueAction_Impl: the local player's SpendMonkeyMoney).
    pub continues:Vec<(u8,u32)>,
    /// Powers used (player, id), for each player's own profile to pay.
    pub powers_used:Vec<(u8,String)>,
    /// Powers each player has used this match (CalloutPoweredUp; powers_used is drained each frame).
    pub powers_count:[u32;MAX_PLAYERS],
    /// Each player's cash given to the others (CalloutMostGenerous), on top of the simulation's
    /// per-player stats (Game::coop_stats, which this adds their actions' placements, spending and
    /// abilities to).
    pub gifted:[f64;MAX_PLAYERS],pub received:[f64;MAX_PLAYERS],
    /// The co-op victory's Freeplay presses (CoopVictoryScreen.FreeplayClick; each player's
    /// CoopConfirmFreeplayPanel ticks): the match enters freeplay once every player still in it
    /// has pressed it (NetworkedUnityToSimulation.EnterFreeplay_Impl).
    pub freeplay_confirmed:[bool;MAX_PLAYERS],
    /// Emotes sent (player, emote id), for the HUD to show.
    pub emotes:Vec<(u8,String)>,
    /// Named Monkey names sent (player, key, name), for the tower panel.
    #[snap(skip = "drained by each player's screen; `names` keeps them")]
    pub monkey_names:Vec<(u8,String,String)>,
    /// Every Named Monkey name so far, for a player who loads this state (keep_names).
    names:BTreeMap<(u8,String),String>,
    /// The game as the match began (before any frame), for Action::Restart; and whether a
    /// restart happened (for the main loop to drop what it holds of the old game).
    #[snap(local = "each player's own, with their hero in the shop")]
    pub start:Option<Box<Game>>,pub restarted:bool,
}
impl Replica{
    pub fn new(slots:Vec<u8>)->Result<Self,String>{
        if slots.len()<2||slots.len()>MAX_PLAYERS||!slots.contains(&0)||slots.iter().enumerate().any(|(i,s)|*s as usize>=MAX_PLAYERS||slots[..i].contains(s)){return Err("Invalid co-op players".into());}
        Ok(Self{slots,owners:BTreeMap::new(),pointers:[None;MAX_PLAYERS],sequences:[0;MAX_PLAYERS],frame:0,speed:1,autoplay:[true;MAX_PLAYERS],away:[false;MAX_PLAYERS],resumed:Vec::new(),remaining:0,placed:Vec::new(),requests:[None;MAX_PLAYERS],donations:Vec::new(),cash_requests:Vec::new(),
            heroes:Default::default(),powers:BTreeMap::new(),continues:Vec::new(),powers_used:Vec::new(),powers_count:[0;MAX_PLAYERS],emotes:Vec::new(),monkey_names:Vec::new(),names:BTreeMap::new(),gifted:[0.0;MAX_PLAYERS],received:[0.0;MAX_PLAYERS],freeplay_confirmed:[false;MAX_PLAYERS],start:None,restarted:false})
    }
    pub fn owns(&self,slot:u8,id:u64)->bool{self.owners.get(&id)==Some(&slot)}
    /// RestartAction: the game as the match began, for the players still in it (their wallets
    /// split the starting cash again when one has left), nothing owned, the speed back to 1.
    fn restart(&mut self,g:&mut Game,start:Game){
        let players=start.coop_wallets.as_ref().map(|w|w.players.clone()).unwrap_or_default();
        *g=start;
        if players!=self.slots{g.coop_wallets=None;}
        self.owners.clear();self.pointers=[None;MAX_PLAYERS];self.placed.clear();self.requests=[None;MAX_PLAYERS];self.donations.clear();self.cash_requests.clear();
        self.gifted=[0.0;MAX_PLAYERS];self.received=[0.0;MAX_PLAYERS];self.freeplay_confirmed=[false;MAX_PLAYERS];self.powers_count=[0;MAX_PLAYERS];
        self.speed=1;self.restarted=true;
        let _=self.prepare(g);
    }
    /// Rebuilds the game as the match began (`start`) with this replica as it was then, for the
    /// match's frames to be played again from the first: a resync after this player's game went
    /// out of sync with the host's. The lobby setup (players, heroes, Powers) stays.
    pub fn resync(&mut self,g:&mut Game)->Result<(),String>{
        let start=self.start.as_ref().ok_or("No match start to resync from")?;
        *g=(**start).clone();
        let mut fresh=Replica::new(self.slots.clone())?;
        fresh.heroes=self.heroes.clone();fresh.powers=std::mem::take(&mut self.powers);fresh.start=self.start.take();
        fresh.restarted=true;
        *self=fresh;
        self.prepare(g)
    }
    /// Loaded from the host's state: what this player's screen takes from it. Names again, and nothing
    /// that others were told while this player was away.
    fn loaded(&mut self){
        self.monkey_names=self.names.iter().map(|((slot,key),name)|(*slot,key.clone(),name.clone())).collect();
        self.placed.clear();self.donations.clear();self.cash_requests.clear();self.continues.clear();self.powers_used.clear();self.emotes.clear();self.resumed.clear();
        self.restarted=true;
    }
    pub fn prepare(&mut self,g:&mut Game)->Result<(),String>{
        if g.coop_wallets.is_none(){g.coop_start_cash(self.slots.len());g.boss_health_for(self.slots.len());g.coop_init_cash(self.slots.clone())?;}
        if let Some(w)=&mut g.coop_wallets{for t in &g.towers{if t.sub.is_none()&& let Some(slot)=self.owners.get(&t.id){w.owners.insert(t.id,*slot);}}}
        Ok(())
    }
    /// NetworkedUnityToSimulation.SetAutoplay_Impl @0x1807f4690: the connected players' switches OR-ed.
    pub fn autoplay_on(&self)->bool{self.slots.iter().any(|&s|self.autoplay[s as usize]&&!self.away[s as usize])}
    /// The next Action::Away for player `me` to send, `gone` being who is disconnected now (the first
    /// connected player speaks for everyone).
    pub fn away_change(&self,me:u8,gone:&[u8])->Option<(u8,bool)>{
        if self.slots.iter().filter(|s|!gone.contains(s)).min()!=Some(&me){return None;}
        self.slots.iter().map(|&s|(s,gone.contains(&s))).find(|&(s,a)|self.away[s as usize]!=a)
    }
    /// How many of player `slot`'s actions the match has taken.
    pub fn taken(&self,slot:u8)->u64{self.sequences[slot as usize]}
    /// The ability bar's button: whichever of the player's towers can use it when the action runs (the first ready one names it).
    pub fn ability(&self,g:&Game,slot:u8,name:&str)->Option<Action>{
        (0..g.towers.len()).find_map(|i|self.tower_ability(g,slot,i,name)).map(|mut a|{if let Action::Ability{any,..}=&mut a{*any=true;}a})
    }
    /// The same for tower `i`'s own button.
    pub fn tower_ability(&self,g:&Game,slot:u8,i:usize,name:&str)->Option<Action>{
        let t=&g.towers[i];if !self.owns(slot,t.id){return None;}
        let index=g.tier(i)?.abilities.iter().position(|a|a.name==name)?;
        if g.ability_cooling(i,name){return None;}
        Some(Action::Ability{tower:t.id,index:index as u16,any:false,at:None,target:None})
    }
    fn tower(&self,g:&Game,slot:u8,id:u64)->Option<usize>{
        if !self.owns(slot,id){return None;}
        g.towers.iter().position(|t|t.id==id&&t.sub.is_none())
    }
    /// As `tower`, or a sub-tower of theirs that can be chosen (Geraldo's Shooty Turret, a Sentry): its panel sells it, sets its
    /// target type and the rest as in single player (SellTower_Impl @0x1807e48a0 takes any tower by its id).
    fn chosen(&self,g:&Game,slot:u8,id:u64)->Option<usize>{
        if !self.owns(slot,id){return None;}
        g.towers.iter().position(|t|t.id==id&&t.sub.as_ref().is_none_or(|s|s.spec.selectable))
    }
    /// Any tower of theirs, sub-towers too (a Beast Handler's beasts have the abilities).
    fn mine(&self,g:&Game,slot:u8,id:u64)->Option<usize>{
        if !self.owns(slot,id){return None;}
        g.towers.iter().position(|t|t.id==id)
    }
    fn inherit(&mut self,g:&mut Game){
        // Newly spawned sentries and pets inherit their creator's owner.
        for tower in &g.towers{
            if let Some(parent)=tower.sub.as_ref().and_then(|s|self.owners.get(&s.parent).copied()){
                self.owners.entry(tower.id).or_insert(parent);
            }
        }
        let alive:std::collections::HashSet<_>=g.towers.iter().map(|t|t.id).collect();
        self.owners.retain(|id,_|alive.contains(id));
        if let Some(w)=&mut g.coop_wallets{for t in &g.towers{if t.sub.is_none()&& let Some(slot)=self.owners.get(&t.id){w.owners.insert(t.id,*slot);}}}
        g.coop_pointers.clear();
        for (&id,&slot) in &self.owners{g.coop_pointers.insert(id,self.pointers[slot as usize]);}
    }
    /// Player `slot` left: Simulation.RedistributeTowers (@0x180b4a5a0). Their towers (not sub
    /// towers) are ordered by worth, most first (OrderByDescending(t => t.worth): the
    /// OrderedEnumerable is built with descending = 1; stable, so ties keep placement order), and
    /// dealt to the remaining players in input order, snake fashion (0, 1, .., n-1, n-1, .., 0,
    /// 0, ..); each tower's sub towers and its projectiles go with it, and the rest of their
    /// projectiles (cash left lying, here their wallet's sold-tower entries) carry on the same
    /// deal. Towers with destroyTowerOnRedistribution are destroyed (only RareQuincyActionFigure,
    /// not in the clone). Their cash: Simulation.RemovePlayer (VERIFIED-DECOMP @0x180b4c1e0) drops
    /// their CashManager and, when it isActivePlayer (always, a playing slot), adds cash / n (f64)
    /// to each of the n remaining players' (Wallets::remove); RedistributePlayerInventory
    /// (@0x180b4a110) counts each dealt tower in its new owner's TowerInventory (the clone's
    /// per-player tier limits count towers by owner, so they follow).
    fn leave(&mut self,g:&mut Game,slot:u8)->bool{
        if !self.slots.contains(&slot)||self.slots.len()<2{return false;}
        // Mod API (versus, `docs/dev/research/mod-versus.md` sec. 8 item 2): `before_player_left`
        // returning `cancel` keeps the redistribution from running: the leaver's towers stay
        // theirs (nobody can sell or upgrade them), their cash and debt go with them, their
        // placement areas stay closed and their Geraldo stock stays theirs.
        let keep=g.mod_runtime.listens("before_player_left")&&{
            let players:Vec<u8>=g.mod_players().into_iter().filter(|&p|p!=slot).collect();
            g.mod_intercept("before_player_left",crate::mod_runtime::Payload::json(serde_json::json!({"player":slot,"players":players}))).cancel
        };
        self.slots.retain(|&s|s!=slot);
        // (One who left no longer holds up freeplay.)
        self.freeplay_if_all(g);
        if keep{
            if let Some(w)=&mut g.coop_wallets{w.drop_player(slot);}
            self.pointers[slot as usize]=None;self.requests[slot as usize]=None;
            return true;
        }
        let mut remaining=self.slots.clone();remaining.sort_unstable();
        let (mut at,mut up)=(0usize,true);
        let mut deal=||{let to=remaining[at];
            if up{at+=1;if at>=remaining.len(){up=false;at=remaining.len()-1;}}
            else if at==0{up=true;}else{at-=1;}
            to};
        let mut theirs:Vec<(u64,f64)>=g.towers.iter().filter(|t|t.sub.is_none()&&self.owners.get(&t.id)==Some(&slot)).map(|t|(t.id,t.invested)).collect();
        theirs.sort_by(|a,b|b.1.total_cmp(&a.1));
        let mut given:BTreeMap<u64,u8>=BTreeMap::new();
        for (id,_) in theirs{given.insert(id,deal());}
        // Sub towers follow their parent, whoever it went to.
        let subs:Vec<(u64,u64)>=g.towers.iter().filter_map(|t|t.sub.as_ref().map(|s|(t.id,s.parent))).collect();
        for (id,parent) in subs{
            if self.owners.get(&id)!=Some(&slot){continue;}
            let to=given.get(&parent).copied().or_else(||self.owners.get(&parent).copied().filter(|o|*o!=slot)).unwrap_or_else(&mut deal);
            given.insert(id,to);
        }
        for (&id,&to) in &given{self.owners.insert(id,to);}
        // Whoever got their Geraldo gets his shop stock too.
        if let Some(to)=g.towers.iter().find(|t|t.sub.is_none()&&g.tower_defs[t.def].0=="Geraldo"&&given.contains_key(&t.id)).map(|t|given[&t.id]){
            g.combine_item_stock(slot,to);
        }
        // Simulation.RedistributePlacementAreaInventory (@0x180b49d70): their areas open to everyone.
        if let Some(a)=&mut g.coop_areas{for area in &mut a.areas{if area.owner==Some(slot){area.owner=None;}}}
        if let Some(w)=&mut g.coop_wallets{
            let ids:Vec<u64>=w.owners.iter().filter(|(_,o)|**o==slot).map(|(id,_)|*id).collect();
            for id in ids{let to=given.get(&id).copied().unwrap_or_else(&mut deal);w.owners.insert(id,to);}
            w.remove(slot);
        }
        self.pointers[slot as usize]=None;self.requests[slot as usize]=None;
        true
    }
    /// The co-op victory screen's players: names and lobby profiles from the match start, each
    /// one's session (the simulation's per-player stats with their towers' pops and damage now,
    /// Powers used, cash given less received, their best Paragon's degree) and their towers.
    pub fn end_view(&self,g:&Game,setup:&rrbtd6_coop::MatchStart,me:u8,away:&[u8],reward:u64,hero_icon:impl Fn(u8,&str)->Option<String>)->crate::coop_end::CoopEndView{
        let players=setup.room.players.iter().filter(|p|self.slots.contains(&p.slot)).map(|p|{
            let i=p.slot as usize;
            let towers:Vec<u64>=self.owners.iter().filter(|(_,o)|**o==p.slot).map(|(id,_)|*id).collect();
            let mut stats=g.coop_stats.get(i).copied().unwrap_or_default();
            for t in g.towers.iter().filter(|t|towers.contains(&t.id)){stats.pops+=t.pops;stats.damage+=t.damage;}
            let paragon_degree=g.towers.iter().filter(|t|towers.contains(&t.id)).filter_map(|t|t.paragon.as_ref().map(|p|p.0)).max().unwrap_or(0);
            let session=crate::callouts::CoopSession{stats,powers:self.powers_count[i],instas:stats.instas,
                generous:self.gifted[i]-self.received[i],paragon_degree,boss_damage:stats.boss_damage as f64};
            crate::coop_end::CoopEndPlayer{slot:p.slot,name:p.name.clone(),level:p.profile.level,medal:p.profile.medal,medals:p.profile.medals,
                hero_icon:(!p.profile.hero.is_empty()).then(||hero_icon(p.slot,&p.profile.hero)).flatten(),
                banner:Some(crate::custom_picture::shown(&p.profile.banner,p.slot==me,crate::custom_picture::Kind::Banner).to_owned()).filter(|b|!b.is_empty()),session,towers,away:away.contains(&p.slot),confirmed:self.freeplay_confirmed[i]}
        }).collect();
        crate::coop_end::CoopEndView{me,players,reward}
    }
    /// A disconnected player is all that Freeplay waits for: whom player `me` tells the others not to wait for (the
    /// first player here speaks for everyone).
    pub fn freeplay_without(&self,g:&Game,me:u8,away:&[u8])->Option<u8>{
        if !g.won||g.freeplay{return None;}
        let mut here=self.slots.iter().filter(|s|!away.contains(s));
        if self.slots.iter().filter(|s|!away.contains(s)).min()!=Some(&me)||!here.all(|&s|self.freeplay_confirmed[s as usize]){return None;}
        self.slots.iter().copied().find(|&s|!self.freeplay_confirmed[s as usize])
    }
    /// Everyone still in the match pressed Freeplay: it starts (for all, at once).
    fn freeplay_if_all(&mut self,g:&mut Game){
        if g.won&&!g.freeplay&&self.slots.iter().all(|&s|self.freeplay_confirmed[s as usize]){g.start_freeplay();self.freeplay_confirmed=[false;MAX_PLAYERS];}
    }
    /// Towers made by the player's action (from index `before` on) are theirs, except one a mod
    /// placed for a player meanwhile (`place_tower` with `player`: already in the wallets' owners).
    fn claim(&mut self,g:&mut Game,before:usize,slot:u8){
        for tower in &g.towers[before.min(g.towers.len())..]{
            let to=g.coop_wallets.as_ref().and_then(|w|w.owners.get(&tower.id).copied()).unwrap_or(slot);
            self.owners.insert(tower.id,to);
            if tower.sub.is_none()&& let Some(w)=&mut g.coop_wallets{w.owners.insert(tower.id,to);}
        }
    }
    fn action(&mut self,g:&mut Game,slot:u8,action:&Action)->bool{
        let before=g.stats;
        g.coop_actor(slot);let accepted=self.apply_action(g,slot,action);g.coop_end_actor();
        // The acting player's share of what the action added to the session stats.
        if accepted&&(slot as usize)<4{
            let (after,st)=(g.stats,&mut g.coop_stats[slot as usize]);
            st.towers_placed+=after.towers_placed.saturating_sub(before.towers_placed);
            for k in 0..5{st.sets[k]+=after.sets[k].saturating_sub(before.sets[k]);}
            st.cash_spent+=(after.cash_spent-before.cash_spent).max(0.0);
            st.instas+=after.instas.saturating_sub(before.instas);
            match action{
                Action::Ability{..}|Action::AbilityLine{..}=>st.abilities+=1,
                Action::Donate{to,amount}=>{self.gifted[slot as usize]+=amount;if let Some(r)=self.received.get_mut(*to as usize){*r+=amount;}},
                _=>{},
            }
        }
        accepted
    }
    /// Does one player's co-op action in the game; false when it isn't allowed.
    fn apply_action(&mut self,g:&mut Game,slot:u8,action:&Action)->bool{
        match action{
            Action::Donate{to,amount}=>{
                // The actor fields are only a compatibility view. Synchronize them
                // after the transfer before the wrapper saves that view back.
                let accepted=g.coop_wallets.as_mut().is_some_and(|w|w.transfer(slot,*to,*amount));
                if accepted{self.donations.push((slot,*to,*amount));}
                g.coop_restore_cash();accepted
            },
            Action::RequestCash=>{
                let previous=self.requests[slot as usize];
                if previous.is_some_and(|at|self.frame.saturating_sub(at)<50){return false;}
                self.requests[slot as usize]=Some(self.frame);self.cash_requests.push(slot);true
            },
            Action::Place{kind,at}=>{
                let Some(def)=g.tower_defs.iter().position(|(id,_)|id==kind)else{return false;};
                if g.hero_def(def).is_some(){
                    // Only the player's own hero, once.
                    if self.heroes[slot as usize].as_deref()!=Some(kind.as_str()){return false;}
                    if g.towers.iter().any(|t|t.sub.is_none()&&g.hero_def(t.def).is_some()&&self.owns(slot,t.id)){return false;}
                }else if !g.shop.iter().any(|s|s.id==*kind){return false;}
                let before=g.towers.len();
                if !g.place(def,*at){return false;}
                self.claim(g,before,slot);
                true
            },
            // (Whether it is in the sender's collection is their own game's to say, as with Powers.)
            Action::Insta{kind,tiers,at}=>{
                let Some(def)=g.tower_defs.iter().position(|(id,_)|id==kind)else{return false;};
                let before=g.towers.len();
                if !g.place_insta(def,*tiers,*at){return false;}
                self.claim(g,before,slot);
                true
            },
            // Sun Temple and Paragon sacrifices take the matching towers whoever owns them
            // (MonkeyTemple.StartSacrifice @0x180d43510: GetTowersInRange, no owner check, each
            // destroyed for its own owner; ParagonTower.StartSacrifice @0x180d54a50: every tower
            // of the base id). The buyer pays from their own cash (CanUpgradeTowerParagon
            // @0x180c26fb0: the tower's owner only, Simulation.GetCash(inputId)).
            Action::Upgrade{tower,path}=>{
                let Some(t)=self.tower(g,slot,*tower)else{return false;};
                // A Paragon is bought only through its confirmation popup (Action::Paragon): a
                // tier-5 press sent before the third tier 5 landed buys nothing when it arrives.
                !g.next_is_paragon(t,*path as usize)&&g.upgrade(t,*path as usize)
            },
            Action::Paragon{tower,extra}=>{
                let Some(t)=self.tower(g,slot,*tower)else{return false;};
                g.buy_paragon(t,*extra)
            },
            Action::Item{index,at}=>{
                let i=*index as usize;
                if i>=g.geraldo_items().len(){return false;}
                if g.item_needs_target(i)!=at.is_some(){return false;}
                let before=g.towers.len();
                if !g.use_item(i,at.unwrap_or([0.0,0.0])){return false;}
                self.claim(g,before,slot);true
            },
            // (Mod API: `on_player_left` with the player and who is left, after the
            // redistribution; the actor is gone, so `ctx.player` is -1.)
            Action::Leave=>{
                if !self.leave(g,slot){return false;}
                if g.mod_runtime.listens("on_player_left"){
                    g.coop_restore_cash();
                    let players=g.mod_players();
                    g.mod_event_player("on_player_left",None,slot as f64,||serde_json::json!({"player":slot,"players":players}));
                }
                true
            },
            Action::Emote{id}=>{if id.is_empty()||id.len()>64{return false;}self.emotes.push((slot,id.clone()));true},
            Action::MonkeyName{key,name}=>{self.monkey_names.push((slot,key.clone(),name.clone()));self.names.insert((slot,key.clone()),name.clone());true},
            // (Its Leave follows in the frame.)
            Action::Remove{..}=>true,
            Action::Continue=>{
                if !g.game_over||!g.continue_enabled(){return false;}
                let cost=g.continue_cost();g.continue_after_defeat();self.continues.push((slot,cost));self.resumed.push((slot,true));true
            },
            Action::Restart=>{
                if !g.game_over{return false;}
                let Some(start)=self.start.as_ref()else{return false;};
                self.restart(g,(**start).clone());self.resumed.push((slot,false));true
            },
            // The script's operations act for the player who pressed it (their wallet).
            // Only an event one of that mod's widgets shown to them binds to a button (its widget
            // actions): a player can't call any other function of the mod's script.
            Action::ModEvent{owner,event}=>{
                if !g.mod_runtime.widgets.iter().any(|w|w.owner==*owner&&w.widget.shown_to(slot)&&w.widget.actions.values().any(|e|e==event)){return false;}
                g.mod_event(event,Some(owner));true
            },
            Action::ModTowerEvent{owner,event,tower}=>{
                if !g.mod_runtime.widgets.iter().any(|w|w.owner==*owner&&w.widget.shown_to(slot)&&!w.widget.tower_types.is_empty()&&w.widget.actions.values().any(|e|e==event)){return false;}
                if !self.owns(slot,*tower){return false;}
                g.mod_event_player(event,Some(owner),slot as f64,||serde_json::json!({"tower":*tower,"player":slot}));true
            },
            Action::ModPick{owner,tag,at}=>{
                // (A pick the mod asked of another player only is refused.)
                if !g.mod_runtime.active()||!g.mod_runtime.pick_allowed(owner,tag,slot){return false;}
                g.mod_map_pick(owner,tag,*at);true
            },
            // Mods' key and mouse events, for this player (`mod_input`).
            Action::ModInput{events,dropped,look,messages}=>{
                if !g.mod_runtime.active(){return false;}
                g.mod_input(slot,events,*dropped,*look,messages);true
            },
            Action::Power{id,at}=>{
                let Some(behaviors)=self.powers.get(id).cloned()else{return false;};
                // (The room's Powers rule: off, or only the utility ones.)
                if !g.power_allowed(id)||!g.power_usable(id,&behaviors){return false;}
                // (As single player: UnityToSimulation.ActivatePower acts at the next step's start;
                // a Power tower is registered to the player then, `step` claims it.)
                if !g.queue_power(id,&behaviors,*at){return false;}
                self.powers_used.push((slot,id.clone()));self.powers_count[slot as usize]+=1;true
            },
            Action::Sell{tower}=>{
                let Some(t)=self.chosen(g,slot,*tower)else{return false;};
                // (P-COOPDECKSOLD, VERIFIED-DECOMP Map.DestroyArea 58.2 @0x181295230: another player's towers on the ship don't keep it; each is
                // sold to its own owner. RRBTD6_NO_COOPDECKSOLD: refused.)
                if std::env::var_os("RRBTD6_NO_COOPDECKSOLD").is_some()&&g.towers.iter().any(|other|other.deck.is_some_and(|(id,_)|id==*tower)&&!self.owns(slot,other.id)){return false;}
                // (The sell button's InGame.SellTower: nothing for a blockSelling model.)
                if g.sell_blocked(t){return false;}
                g.sell(t);!g.towers.iter().any(|t|t.id==*tower)
            },
            Action::ThemeUpgrade{tower}=>{
                // (PerformTsmThemeAction_Impl @0x1807e0ec0 acts only for the tower's owner; a map
                // tower the clone gave no owner (the statue: CreateTowerAction's
                // ownerOfReleasedTower) takes anyone's, and Upgrade makes it theirs.)
                if self.owners.get(tower).is_some_and(|&s|s!=slot){return false;}
                let Some(t)=g.towers.iter().position(|x|x.id==*tower&&x.sub.is_none())else{return false;};
                if g.projectile_upgrades(t).is_none()&&!g.magus_can_toggle(t){return false;}
                g.queued_themes.push((*tower,Some(slot)));true
            },
            Action::Spell{tower,spell}=>{
                let Some(t)=self.tower(g,slot,*tower)else{return false;};
                g.corvus_cast(t,*spell)
            },
            Action::Target{tower,mode}=>{
                let Some(t)=self.chosen(g,slot,*tower)else{return false;};
                let Some(&mode)=TARGETS.get(*mode as usize)else{return false;};
                if !g.target_modes(t).contains(&mode){return false;}
                g.set_target(t,mode);true
            },
            Action::Point{tower,at}=>{
                let Some(t)=self.chosen(g,slot,*tower)else{return false;};
                if g.is_necro(t){g.necro_select(t,*at);return true;}
                if g.tech_spawn_at(t,*at)||g.ambush_at(t,*at){return true;}
                // (P-PATROL: a patrol pick's two points come together, TowerChange::Patrol.)
                if g.towers[t].target==TargetMode::Patrol||!g.uses_point(t){return false;}
                g.set_point(t,*at)
            },
            Action::StartRound=>{g.start_round();true},
            Action::Pointer{at}=>{self.pointers[slot as usize]=Some(*at);true},
            Action::Collect{at}=>{g.collect_cash(*at);true},
            Action::Speed{value}=>{self.speed= *value;true},
            Action::AutoStart{value}=>{self.autoplay[slot as usize]= *value;true},
            // (The host lets it name another player only as it sees them.)
            Action::Away{slot:who,away}=>{
                if *who==slot||!self.slots.contains(who){return false;}
                self.away[*who as usize]= *away;true
            },
            Action::Freeplay=>{
                if !g.won||g.freeplay||self.freeplay_confirmed[slot as usize]{return false;}
                self.freeplay_confirmed[slot as usize]=true;
                self.freeplay_if_all(g);true
            },
            // (The host lets it name another player only while they are disconnected.)
            Action::FreeplayWithout{slot:gone}=>{
                eprintln!("co-op: Freeplay without player {} (from player {}): won {}, freeplay {}, pressed {:?}, here {:?}",gone+1,slot+1,g.won,g.freeplay,self.freeplay_confirmed,self.slots);
                if *gone==slot||!g.won||g.freeplay||!self.freeplay_confirmed[slot as usize]||!self.slots.contains(gone){return false;}
                self.freeplay_confirmed[*gone as usize]=true;
                self.freeplay_if_all(g);true
            },
            Action::Special{tower}=>{
                let Some(t)=self.tower(g,slot,*tower)else{return false;};g.toggle_stance(t);g.collect_bank(t);true
            },
            // The selection menu's settings, as the single-player handlers apply them.
            Action::Tower{tower,change}=>{
                let Some(t)=self.chosen(g,slot,*tower)else{return false;};
                match change{
                    TowerChange::CamoPriority(on)=>{g.towers[t].camo_prio= *on;true},
                    TowerChange::MarkedPriority(on)=>g.set_marked_prio(t,*on),
                    TowerChange::Submerged(on)=>{
                        if !g.can_submerge(t){return false;}
                        g.towers[t].submerged= *on;
                        if !*on&&g.towers[t].target==TargetMode::Submerge{g.towers[t].target=TargetMode::First;}
                        true
                    },
                    TowerChange::Reverse=>{g.reverse_air(t);true},
                    TowerChange::Hand{left}=>{g.towers[t].flip= *left;true},
                    TowerChange::LeftTarget(code)=>{let Some(&mode)=TARGETS.get(*code as usize)else{return false;};g.towers[t].left_target=mode;true},
                    TowerChange::DefaultPoint=>{g.default_point(t);true},
                    TowerChange::Stance=>g.toggle_stance(t),
                    TowerChange::SwapWeapon(b)=>g.swap_weapon(t,*b),
                    TowerChange::Pursuit(on)=>g.rosalia_pursuit(t,*on),
                    TowerChange::Jump{at}=>g.rosalia_jump(t,*at),
                    // (SelectMultiPointInput @0x180e0e7f0 is open in Patrol only.)
                    TowerChange::Patrol{from,to}=>g.towers[t].target==TargetMode::Patrol&&g.set_patrol(t,[*from,*to]),
                    TowerChange::ToggleAbility=>g.toggle_ability(t),
                    TowerChange::Recharge=>g.recharge(t),
                    TowerChange::CollectBank=>{g.collect_bank(t);true},
                    // (BankDeposits.OnTsmThemeAction: from the tower owner's cash, the actor's here.)
                    TowerChange::RegrowLink{farm}=>{let Some(f)=g.towers.iter().position(|x|x.id==*farm)else{return false;};g.regrow_link(t,f)},
                    TowerChange::TechManual(on)=>g.tech_set_manual(t,*on),
                    TowerChange::BankDeposit=>{let v=g.bank_deposit_amount(t);if v<=0.0{return false;}g.bank_deposit(t);true},
                    TowerChange::MovePet{slot,at}=>g.move_pet(t,*slot as usize,*at),
                    // (Only a tower BeastHandlerLeash's merge list holds for that slot.)
                    TowerChange::Merge{slot,into}=>{
                        let slot=*slot as usize;
                        let Some(dst)=g.merge_targets(t,slot).into_iter().find(|&d|g.towers[d].id==*into)else{return false;};
                        g.merge_beast(t,slot,dst)
                    },
                }
            },
            // Map.SellRemoveable takes the cash of the player who bought it; anyone may.
            Action::Removeable{index}=>g.sell_removeable(*index as usize),
            Action::MapClick{index}=>g.map_click_index(*index as usize),
            Action::Gizmo{index}=>{if (*index as usize)<g.gizmo_count(){g.queued_gizmos.push((*index as usize,Some(slot)));}true}
            Action::CollectBanks=>{
                let banks:Vec<usize>=(0..g.towers.len()).filter(|&o|g.towers[o].bank>0.0&&self.owns(slot,g.towers[o].id)).collect();
                for o in banks{g.collect_bank(o);}
                true
            },
            Action::Ability{tower,index,any,at,target}=>{
                let Some(t)=self.mine(g,slot,*tower)else{return false;};
                let other=if let Some(id)=target{let Some(index)=g.towers.iter().position(|t|t.id==*id)else{return false;};Some(index)}else{None};
                g.coop_ability(t,*index as usize,*any,*at,other)
            },
            Action::AbilityLine{tower,index,from,to}=>{
                let Some(t)=self.mine(g,slot,*tower)else{return false;};
                g.coop_ability_line(t,*index as usize,*from,*to)
            },
        }
    }
    pub fn active(&self)->bool{self.remaining>0}
    pub fn begin(&mut self,g:&mut Game,frame:&Frame)->Result<Vec<bool>,String>{
        if self.active()||frame.number!=self.frame+1||frame.actions.len()>128{return Err("Simulation frame is out of order".into());}
        crate::coop_play::log_input(frame);
        // Validate the entire batch before mutating anything.
        let mut sequences=self.sequences;
        for input in &frame.actions{
            if !self.slots.contains(&input.slot)||!input.action.valid(){return Err("Invalid co-op action".into());}
            let seq=&mut sequences[input.slot as usize];
            if input.sequence!=*seq+1{return Err("Co-op input sequence differs".into());}*seq=input.sequence;
        }
        self.sequences=sequences;
        self.prepare(g)?;
        let mut results=Vec::new();
        for input in &frame.actions{
            let accepted=self.action(g,input.slot,&input.action);
            if accepted&&matches!(input.action,Action::Place{..}|Action::Insta{..})
                && let Some(t)=g.towers.iter().rev().find(|t|t.sub.is_none()&&self.owns(input.slot,t.id)){self.placed.push((input.slot,t.id));}
            if crate::coop_play::on()&&let Action::Insta{kind,tiers,..}=&input.action{
                eprintln!("co-op play: insta {} {kind} {tiers:?}, slot {}, frame {}",if accepted{"placed"}else{"refused"},input.slot,frame.number);
            }
            results.push(accepted);
        }
        self.inherit(g);self.remaining=STEPS_PER_FRAME;Ok(results)
    }
    pub fn step(&mut self,g:&mut Game)->bool{
        if !self.active(){return false;}
        g.coop_restore_cash();
        let was_active=g.round_active;g.step();if self.autoplay_on(){g.auto_start_round(was_active);}
        // (A queued Power's tower: its player, from the wallet's owners.)
        if let Some(w)=&g.coop_wallets{for t in &g.towers{if t.sub.is_none()&&!self.owners.contains_key(&t.id)&& let Some(s)=w.owners.get(&t.id){self.owners.insert(t.id,*s);}}}
        self.remaining-=1;
        if self.remaining==0{self.frame+=1;self.inherit(g);return true;}false
    }
    #[cfg(test)]
    pub fn apply(&mut self,g:&mut Game,frame:&Frame)->Result<Vec<bool>,String>{
        let results=self.begin(g,frame)?;
        while self.active(){self.step(g);}Ok(results)
    }
    /// Diagnostic checksum, including private simulation clocks/RNG. This is not
    /// yet a full-state serializer and must not be treated as proof of determinism.
    pub fn digest(&self,g:&Game)->[u8;32]{
        let mut hash=blake3::Hasher::new();hash.update(&g.coop_digest());
        hash.update(&self.frame.to_le_bytes());
        hash.update(&[self.speed]);for i in 0..MAX_PLAYERS{hash.update(&[self.autoplay[i] as u8,self.away[i] as u8]);}
        for request in self.requests{hash.update(&request.unwrap_or(u64::MAX).to_le_bytes());}
        hash.update(&serde_json::to_vec(&(&self.owners,&self.pointers,&self.sequences)).expect("finite validated replica state"));
        *hash.finalize().as_bytes()
    }
}

/// UI-only optimistic record of a locally queued `Action::Place` until its frame executes.
#[derive(Clone,Debug)]
pub struct PendingPlace{pub seq:u64,pub def:usize,pub kind:String,pub at:[f32;2],pub cost:f64,pub is_hero:bool,pub free_used:bool,
    /// An Insta Monkey's tiers.
    pub insta:Option<[u8;3]>}

/// The match's state on its way between two games (saved_state.rs): a player with many frames to catch up
/// on asks for the host's, and replays until it comes; whatever goes wrong, the replay gets there.
#[derive(Default)]
pub struct States{
    /// What the game has since the match began: the hash goes with the request.
    known:Option<rrbtd6_snap::Known>,
    asked:Option<std::time::Instant>,failed:u8,
    /// (RRBTD6_COOP_RESYNC_REPLAY=1: after a resync no state is asked for, so the digest log shows what playing
    /// the frames from the first makes on this computer: a loaded state's fault or the computer's.)
    replaying:bool,
    /// Players who asked, with what their game has.
    wanted:Vec<(u8,[u8;32])>,
    packing:Vec<(u8,u64,std::sync::mpsc::Receiver<Vec<u8>>)>}
/// Ask for the state with more frames than this to catch up on (replaying makes 25 to 60 a second).
const STATE_WORTH:usize=150;
/// Ask again after this long without one, and give up after so many that didn't load.
const STATE_ASK_AGAIN:std::time::Duration=std::time::Duration::from_secs(15);
const STATE_FAILS:u8=2;
impl States{
    fn known(&mut self,r:&Replica)->Result<&rrbtd6_snap::Known,String>{
        if self.known.is_none(){self.known=Some(crate::saved_state::known(r)?);}
        self.known.as_ref().ok_or_else(||"no match start".into())
    }
    /// Numbers what the game has at the match's start, while it loads (tens of milliseconds).
    pub fn ready(&mut self,r:&Replica){
        if let Ok(known)=self.known(r)&&std::env::var_os("RRBTD6_COOP_DEBUG").is_some(){eprint!("{}",crate::saved_state::describe(r,known));}
    }
    /// The request to send now, with `backlog` frames to catch up on.
    pub fn ask(&mut self,r:&Replica,backlog:usize)->Option<rrbtd6_coop::Command>{
        if self.replaying||backlog<=STATE_WORTH||self.failed>=STATE_FAILS||self.asked.is_some_and(|t|t.elapsed()<STATE_ASK_AGAIN){return None;}
        self.asked=Some(std::time::Instant::now());
        Some(rrbtd6_coop::Command::WantState{known:self.known(r).ok()?.hash})
    }
    /// The game starts again from the match's beginning (a resync): it may ask at once.
    pub fn rebuilt(&mut self){self.asked=None;self.replaying=std::env::var_os("RRBTD6_COOP_RESYNC_REPLAY").is_some();}
    /// Player `slot` asks for this game's state (Event::WantState).
    pub fn want(&mut self,slot:u8,known:[u8;32]){self.wanted.retain(|w|w.0!=slot);self.wanted.push((slot,known));}
    /// Between two frames: the states asked for are written (compressed on another thread); the ones
    /// ready to send come back.
    pub fn serve(&mut self,g:&Game,r:&Replica)->Vec<rrbtd6_coop::Command>{
        if !self.wanted.is_empty()&&!r.active(){
            for (slot,theirs) in std::mem::take(&mut self.wanted){
                let made=self.known(r).and_then(|k|if k.hash==theirs{crate::saved_state::bytes(g,r,k)}else{Err("their game's data differs".into())});
                match made{
                    Ok(plain)=>{
                        let (tx,rx)=std::sync::mpsc::channel();
                        std::thread::spawn(move||{if let Ok(packed)=crate::saved_state::pack(&plain,&theirs){let _=tx.send(packed);}});
                        self.packing.push((slot,r.frame,rx));
                    },
                    Err(e)=>eprintln!("co-op: no state for player {}: {e}",slot+1),
                }
            }
        }
        let mut out=Vec::new();
        self.packing.retain(|(slot,frame,rx)|match rx.try_recv(){
            Ok(bytes)=>{eprintln!("co-op: state of frame {frame} for player {} ({} KB)",*slot+1,bytes.len()>>10);out.push(rrbtd6_coop::Command::State{slot:*slot,frame:*frame,bytes});false},
            Err(e)=>e==std::sync::mpsc::TryRecvError::Empty,
        });
        out
    }
    /// The host's state after `frame` over this game: true when it is loaded (the frames up to it
    /// aren't to be played any more, and it is to be acknowledged).
    pub fn load(&mut self,g:&mut Game,r:&mut Replica,frame:u64,bytes:&[u8])->bool{
        self.asked=None;
        if frame<=r.frame{return false;}
        let (mut game,mut replica)=(None,None);
        let loaded=self.known(r).and_then(|k|crate::saved_state::open(bytes,k)).and_then(|(ng,nr)|{
            if nr.frame!=frame||!nr.slots.iter().all(|s|(*s as usize)<MAX_PLAYERS){return Err("saved state: another frame's".into());}
            if ng.coop_wallets.as_ref().is_some_and(|w|!w.sane()){return Err("saved state: a player who isn't there".into());}
            game=Some(ng);replica=Some(nr);Ok(())
        });
        match (loaded,game,replica){
            (Ok(()),Some(mut ng),Some(mut nr))=>{nr.keep_local(r);ng.keep_local(g);*r=nr;*g= *ng;r.loaded();
                // (The host waits ten seconds for this player now, transport.rs CATCH_UP_WAIT: another state
                // only if the frames since this one take longer than that.)
                self.asked=std::time::Instant::now().checked_sub(STATE_ASK_AGAIN-std::time::Duration::from_secs(10));
                eprintln!("co-op: loaded the host's state of frame {frame} ({} KB)",bytes.len()>>10);true},
            (Err(e),..)=>{self.failed+=1;eprintln!("co-op: the host's state wasn't loaded, replaying: {e}");false},
            _=>false,
        }
    }
}

pub struct Runtime{pub replica:Replica,pub states:States,acc:f32,host_acc:f32,
    /// Replaying a backlog of frames (a rejoin's catch-up: the game's CoopSyncingPopup).
    pub catching_up:bool,
    /// Optimistic local placements awaiting their host frame (never enters simulation state).
    pub pending_places:Vec<PendingPlace>,
    /// Local `Action::Place` inputs rejected by the simulation, surfaced once for HUD feedback.
    pub rejected_places:Vec<(String,[f32;2])>,
    /// True when `restarted` came from a mid-match resync rather than a user `Action::Restart`.
    pub resynced:bool}
/// More frames queued than this: replay them as fast as a frame's time allows.
const CATCH_UP_BACKLOG:usize=2*rrbtd6_coop::IN_FLIGHT;
/// A render frame's time for replaying (the rest draws the frame).
const CATCH_UP_BUDGET:std::time::Duration=std::time::Duration::from_millis(40);
impl Runtime{
    pub fn new(slots:Vec<u8>,g:&mut Game)->Result<Self,String>{let mut replica=Replica::new(slots)?;replica.prepare(g)?;Ok(Self{replica,states:States::default(),acc:0.0,host_acc:0.0,catching_up:false,pending_places:Vec::new(),rejected_places:Vec::new(),resynced:false})}
    /// Queues a local `Action::Place` ghost and cash/hero reservation until its frame arrives.
    pub fn queue_place(&mut self,g:&Game,seq:u64,def:usize,at:[f32;2],insta:Option<[u8;3]>){
        let Some((kind,_))=g.tower_defs.get(def) else{return};
        let used=self.pending_free(kind);
        let free_used=insta.is_none()&&g.free_tower_count(def)>used;
        let cost=if insta.is_some(){0.0}else{g.place_cost_after(def,at,used)};
        self.pending_places.push(PendingPlace{seq,def,kind:kind.clone(),at,cost,is_hero:g.hero_def(def).is_some(),free_used,insta});
    }
    pub fn pending_cash(&self)->f64{self.pending_places.iter().map(|p|p.cost).sum()}
    pub fn pending_free(&self,kind:&str)->i32{self.pending_places.iter().filter(|p|p.free_used&&p.kind==kind).count() as i32}
    pub fn pending_hero(&self)->bool{self.pending_places.iter().any(|p|p.is_hero)}
    /// True if placing `def` at `p` overlaps an unconfirmed local placement ghost.
    pub fn pending_overlaps(&self,g:&Game,def:usize,tiers:[u8;3],p:[f32;2])->bool{
        if def>=g.tower_defs.len(){return false;}
        let (r,my_foot)=g.tier_foot(def,tiers);
        if my_foot.ignore_overlap{return false;}
        self.pending_places.iter().any(|q|{
            if q.def>=g.tower_defs.len(){return false;}
            let (er,ef)=g.tier_foot(q.def,q.insta.unwrap_or_default());
            !ef.no_block&&er>0.0&&Game::footprints_overlap(p,r,my_foot.rect,q.at,er,ef.rect)
        })
    }
    /// Placement validity in co-op including local pending cash, free charges, hero slot, and ghosts.
    pub fn place_ok(&self,g:&Game,def:usize,p:[f32;2],insta:Option<[u8;3]>)->bool{
        let Some((kind,_))=g.tower_defs.get(def) else{return false};
        if let Some(tiers)=insta{
            // (A second tier 5 of the path waits for the first to land.)
            let five=|x:[u8;3]|(0..3).filter(move|&k|x[k]>=5);
            let queued=self.pending_places.iter().any(|q|q.def==def&&q.insta.is_some_and(|x|five(x).any(|k|tiers[k]>=5)));
            return !queued&&g.can_place_insta(def,tiers,p)&&!self.pending_overlaps(g,def,tiers,p);
        }
        g.can_place_now(def,p,self.pending_cash(),self.pending_free(kind),self.pending_hero())&&!self.pending_overlaps(g,def,[0;3],p)
    }
    /// `place_ok` without the cash (the ring and the release: Game::can_place_spot).
    pub fn spot_ok(&self,g:&Game,def:usize,p:[f32;2],insta:Option<[u8;3]>)->bool{
        if insta.is_some(){return self.place_ok(g,def,p,insta);}
        g.can_place_spot(def,p,self.pending_hero())&&!self.pending_overlaps(g,def,[0;3],p)
    }
    fn begin_frame(&mut self,g:&mut Game,frame:&Frame,me:u8)->Result<(),String>{
        let results=self.replica.begin(g,frame)?;
        for (input,accepted) in frame.actions.iter().zip(results){
            if input.slot==me&&!accepted&& let Action::Place{kind,at}|Action::Insta{kind,at,..}=&input.action{
                self.rejected_places.push((kind.clone(),*at));
            }
        }
        let done_seq=self.replica.sequences[me as usize];
        self.pending_places.retain(|p|p.seq>done_seq);
        if self.replica.restarted{self.pending_places.clear();self.rejected_places.clear();}
        Ok(())
    }
    /// `update`, stopped by a panic (a bug, or a state a changed host made up): the match ends with a message, where
    /// the game closed (solo's steps are caught too, sim_thread.rs). The panic hook writes the crash report, and the
    /// game shown goes back to the match's start, as drawing the broken one could panic too.
    pub fn caught(&mut self,g:&mut Game,update:impl FnOnce(&mut Self,&mut Game)->Result<(),String>)->Result<(),String>{
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(||update(self,g))).unwrap_or_else(|_|{
            self.replica.resync(g)?;self.resynced=true;
            Err("This game ran into an error and left the match. There is a crash report in the logs folder.".into())
        })
    }
    pub fn update(&mut self,g:&mut Game,front:&mut crate::frontend::FrontEnd,dt:f32)->Result<(),String>{
        front.coop_poll();
        if front.coop_failed(){return Err(front.coop_status().to_owned());}
        let me=front.coop_slot();
        if !front.coop_running(){self.acc=0.0;self.host_acc=0.0;g.coop_project_cash(me);return Ok(());}
        // Out of sync with the host: rebuilt as the match began; the queued frames (every one so
        // far) replay below as a backlog, acknowledged again.
        if front.coop_take_resync().is_some(){self.replica.resync(g)?;self.states.rebuilt();self.acc=0.0;self.pending_places.clear();self.rejected_places.clear();self.resynced=true;}
        g.coop_restore_cash();
        for (slot,known) in front.coop_states_wanted(){self.states.want(slot,known);}
        for state in self.states.serve(g,&self.replica){front.coop_send(state);}
        if let Some((frame,bytes))=front.coop_take_state()&&self.states.load(g,&mut self.replica,frame,&bytes){
            front.coop_drop_frames(frame);
            front.coop_send(rrbtd6_coop::Command::Ack{frame,digest:self.replica.digest(g)});
            self.acc=0.0;self.pending_places.clear();self.rejected_places.clear();self.resynced=true;
        }
        if front.coop_host(){
            self.host_acc+=dt.min(0.25)*self.replica.speed as f32;
            while self.host_acc>=STEPS_PER_FRAME as f32/crate::game::FPS{
                front.coop_send(rrbtd6_coop::Command::Advance);
                self.host_acc-=STEPS_PER_FRAME as f32/crate::game::FPS;
            }
        }
        // A rejoin's backlog (the whole match after closing the game) replays as fast as the frame's
        // time allows, acknowledging as it goes; then the match goes on at its speed.
        self.catching_up=front.coop_backlog()>CATCH_UP_BACKLOG;
        if self.catching_up{
            let began=std::time::Instant::now();
            // Cap catch-up frames per render frame so synchronous Ack bursts don't flood the channel.
            let mut acks=0usize;
            while began.elapsed()<CATCH_UP_BUDGET&&acks<32{
                if !self.replica.active(){
                    let Some(frame)=front.coop_frame()else{break};
                    self.begin_frame(g,&frame,me)?;
                }
                if self.replica.step(g){
                    let digest=self.replica.digest(g);crate::coop_play::log_digest(&self.replica,g,&digest);
                    front.coop_send(rrbtd6_coop::Command::Ack{frame:self.replica.frame,digest});
                    acks+=1;
                    for state in self.states.serve(g,&self.replica){front.coop_send(state);}
                }
            }
            if !front.coop_host()&&let Some(ask)=self.states.ask(&self.replica,front.coop_backlog()){front.coop_send(ask);}
            self.acc=0.0;g.coop_project_cash(me);return Ok(());
        }
        // Drain mild jitter backlogs smoothly so input delay doesn't accumulate across spikes.
        let backlog=front.coop_backlog();
        let drain_scale=if backlog>=4{1.35}else if backlog>=2{1.15}else{1.0};
        self.acc+=dt.min(0.25)*self.replica.speed as f32*drain_scale;
        while self.acc>=1.0/crate::game::FPS{
            if !self.replica.active(){
                let Some(frame)=front.coop_frame()else{self.acc=0.0;break;};
                self.begin_frame(g,&frame,me)?;
            }
            if self.replica.step(g){
                let digest=self.replica.digest(g);crate::coop_play::log_digest(&self.replica,g,&digest);
                front.coop_send(rrbtd6_coop::Command::Ack{frame:self.replica.frame,digest});
                for state in self.states.serve(g,&self.replica){front.coop_send(state);}
                // (Playtests, three_round.py: every player's state as the match ended.)
                static ENDED:std::sync::Once=std::sync::Once::new();
                if (g.won||g.game_over)&&std::env::var_os("RRBTD6_COOP_PLAYTEST").is_some(){ENDED.call_once(||{
                    let hash:String=digest.iter().take(8).map(|b|format!("{b:02x}")).collect();
                    eprintln!("co-op: match {} in frame {}, round {}, state {hash}",if g.won{"won"}else{"lost"},self.replica.frame,g.round+1);
                });}
                if self.replica.frame==180&&std::env::var_os("RRBTD6_COOP_PLAYTEST").is_some()
                    && let Some(path)=std::env::var_os("RRBTD6_COOP_RESULT_OUT"){
                        let result=serde_json::json!({"contentTowers":g.tower_defs.iter().filter(|(_,d)|d.model.is_some()).map(|(id,_)|id).collect::<Vec<_>>(),"frame":self.replica.frame,"digest":digest,"owners":self.replica.owners,"cash":g.cash,"wallets":g.coop_wallets.as_ref().map(|w|w.balances),"debts":g.coop_wallets.as_ref().map(|w|w.debts),"popped":g.popped,"round":g.round,"towers":g.towers.iter().map(|t|(&g.tower_defs[t.def].0,t.id,t.tiers)).collect::<Vec<_>>()});
                        std::fs::write(path,result.to_string()).map_err(|e|e.to_string())?;
                    }
            }
            self.acc-=1.0/crate::game::FPS;
        }
        g.coop_project_cash(me);Ok(())
    }
}

#[cfg(test)]mod tests{
    use super::*;
    use crate::game::tests_support;
    use rrbtd6_coop::Input;
    fn input(slot:u8,sequence:u64,action:Action)->Input{Input{slot,sequence,action}}
    #[test]
    fn a_tier_five_upgrade_press_never_buys_the_paragon(){
        let mut g=tests_support::game();
        let mut r=Replica::new(vec![0,1]).unwrap();r.prepare(&mut g).unwrap();
        let dart=g.tower_defs.iter().position(|(n,_)|n=="DartMonkey").unwrap();
        // (Placed by the player, so the towers are theirs.)
        if let Some(w)=g.coop_wallets.as_mut(){w.balances=[1e7;4];}
        let mut frame=0;
        let mut act=|g:&mut Game,r:&mut Replica,a:Action|{frame+=1;r.apply(g,&Frame{number:frame,actions:vec![input(0,frame,a)]}).unwrap()[0]};
        for (i,tiers) in [[5,0,0],[0,5,0],[0,0,5]].into_iter().enumerate(){
            let c=g.track.pos(180.0+120.0*i as f32);
            let at=(24..80).flat_map(|k|(0..24).map(move|a|{let a=a as f32/24.0*std::f32::consts::TAU;[c[0]+k as f32*a.cos(),c[1]+k as f32*a.sin()]})).find(|&p|g.can_place(dart,p)).unwrap();
            assert!(act(&mut g,&mut r,Action::Place{kind:"DartMonkey".into(),at}));
            g.towers[i].tiers=tiers;
        }
        if let Some(w)=g.coop_wallets.as_mut(){w.balances=[1e7;4];}
        assert!(g.next_is_paragon(0,0));
        let id=g.towers[0].id;
        assert!(!act(&mut g,&mut r,Action::Upgrade{tower:id,path:0}));
        assert!(g.towers.len()==3&&g.towers.iter().all(|t|t.paragon.is_none()));
        assert!(act(&mut g,&mut r,Action::Paragon{tower:id,extra:0.0}),"the popup's Confirm still buys it");
    }
    fn spots()->[[f32;2];2]{let mut g=tests_support::game();let dart=g.tower_defs.iter().position(|(n,_)|n=="DartMonkey").unwrap();let a=tests_support::place_near(&mut g,dart,180.0);let p=g.towers[a].pos;let b=tests_support::place_near(&mut g,dart,240.0);[p,g.towers[b].pos]}
    /// Where a tower may go in co-op is where single player allows it, inside the player's own area: for two, three and four players,
    /// every division, any seats, and after a player has left (their area is then everybody's). Nothing else makes a free spot red.
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn a_spot_is_red_only_where_single_player_or_the_division_says_so(){
        let json:serde_json::Value=serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"),"/../local_extracted/game/coop_areas.json")).unwrap()).unwrap();
        let base=tests_support::game();let dart=base.tower_defs.iter().position(|(n,_)|n=="DartMonkey").unwrap();
        let spots:Vec<[f32;2]>=(-14..=14).flat_map(|x|(-11..=11).map(move|y|[x as f32*10.0+3.3,y as f32*10.0+1.7])).collect();
        let alone:Vec<bool>=spots.iter().map(|&p|base.can_place_tiered(dart,[0;3],p)).collect();
        assert!(alone.iter().filter(|a|**a).count()>100);
        for division in 0..7u8{for seats in [vec![0u8,1],vec![0,2],vec![0,3],vec![0,1,2],vec![0,2,3],vec![0,1,2,3]]{
            let name=crate::frontend::coop_menu::division_name(division).unwrap();let at=format!("{name}, seats {seats:?}");
            let mut g=base.clone();g.cash=1e6;let mut r=Replica::new(seats.clone()).unwrap();r.prepare(&mut g).unwrap();
            g.coop_areas=Some(crate::game::coop_areas::CoopAreas::load(&json,name,&seats).unwrap());
            let free=|g:&mut Game,me:u8|{g.coop_project_cash(me);let v:Vec<bool>=spots.iter().map(|&p|g.can_place_spot(dart,p,false)).collect();
                // (What the game does with the place agrees with what the pointer shows.)
                for (k,&p) in spots.iter().enumerate(){assert_eq!(v[k],alone[k]&&g.coop_area_allows(me,p));}g.coop_restore_cash();v};
            let seen:Vec<Vec<bool>>=seats.iter().map(|&s|free(&mut g,s)).collect();
            for (k,&ok) in alone.iter().enumerate(){assert!(!ok||seen.iter().any(|v|v[k]),"{at}: {:?} is nobody's",spots[k]);}
            for (s,v) in seats.iter().zip(&seen){let n=v.iter().filter(|x|**x).count();assert!(n>0,"{at}: player {s} can place nowhere");if name=="FreeForAll"{assert_eq!(v,&alone,"{at}");}}
            // One leaves: what was theirs is open to the others.
            let gone=*seats.last().unwrap();let theirs=seen.last().unwrap();
            r.apply(&mut g,&Frame{number:1,actions:vec![input(gone,1,Action::Leave)]}).unwrap();
            for &s in &seats[..seats.len()-1]{let v=free(&mut g,s);assert!(theirs.iter().zip(&v).all(|(a,b)|!a||*b),"{at}: {gone} left, {s}");}
        }}
    }
    /// Every difficulty and mode the lobby offers, for the host and a guest: the price in the shop is the one charged, it is BTD6
    /// 58.2's, the same in single player, and still so after a Continue, in Freeplay, after a rejoin and a Restart; so are the upgrade, the sale, the start cash,
    /// lives, rounds and bloon speed. (0.876 showed the Medium price in every mode: a Wizard at $250 in CHIMPS, charged $270.)
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn every_mode_shows_and_charges_btd6s_prices_for_every_player(){
        let root=std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"),"/../local_extracted"));
        let json=std::fs::read_to_string(root.join("game/game.json")).unwrap();
        // (Impoppable's $165 upgrade, not $170: P-COSTTWICE, recording exam_a_033.)
        // The Dart Monkey, Wizard and Quincy, the Dart's first upgrade; lives, first and last round, bloon speed.
        let easy=([170.0,210.0,460.0,120.0],200.0,1,40,1.0);let medium=([200.0,250.0,540.0,140.0],150.0,1,60,1.1);
        let hard=([215.0,270.0,585.0,150.0],100.0,3,80,1.25);
        let mut modes=0;
        for d in 0..3u8{for m in 0..7u8{
            let Some(name)=crate::frontend::coop_menu::mode_name(d,m)else{continue};modes+=1;
            let (prices,lives,first,last,speed)=match name.as_str(){
                "Impoppable"=>([240.0,300.0,650.0,165.0],1.0,6,100,1.25),"CHIMPS"=>(hard.0,1.0,6,100,1.25),"Easy Deflation"=>(easy.0,200.0,31,60,1.0),
                _=>[easy,medium,hard][d as usize]};
            let start=match name.as_str(){"Easy Deflation"=>20000.0,"Hard HalfCash"=>325.0,_=>650.0};
            let built=|hero:Option<&str>|{let mut data=crate::game_data_with(root,&json,None,"MonkeyMeadow",false,false);data.mode=name.clone();let mut g=Game::new(data);if let Some(h)=hero{g.coop_local_hero(h);}g};
            let price=|g:&Game,kind:&str|{let def=g.tower_defs.iter().position(|(n,_)|n==kind).unwrap();(g.shop_cost(def),g.place_cost(def,[-4000.0,-4000.0]))};
            let sold=|name:&str|!g_locked(name,&built(None));
            let mut solo=built(Some("Quincy"));
            assert_eq!((solo.cash,solo.lives,solo.round+1,solo.total_rounds()),(start,lives,first,last),"{name}");
            assert!(solo.defs.iter().any(|d|(d.speed-25.0*speed).abs()<1e-3),"{name}: a Red Bloon's speed");
            // What single player pays for a Dart Monkey with an upgrade, and gets back for it.
            let at=[free_spot(&solo,"DartMonkey",150.0),free_spot(&solo,"DartMonkey",400.0)];
            solo.cash=1e6;
            let dart=solo.tower_defs.iter().position(|(n,_)|n=="DartMonkey").unwrap();
            let alone=sold("DartMonkey").then(||{
                assert!(solo.place(dart,at[0]));let a=solo.cash;assert_eq!(solo.next_upgrade(0,0).unwrap().1,prices[3],"{name}: upgrade");
                assert!(solo.upgrade(0,0));let b=solo.cash;solo.sell_ui(0);[1e6-a,a-b,solo.cash-b]});
            // The host with Quincy, the guest with Gwendolin: two games, both with the whole match.
            let mut games:Vec<(Game,Replica)>=["Quincy","Gwendolin"].iter().map(|h|{
                let mut g=built(Some(h));g.cash=2e6;g.freeplay_seed=5;let mut r=Replica::new(vec![0,1]).unwrap();r.heroes=[Some("Quincy".into()),Some("Gwendolin".into()),None,None];
                r.prepare(&mut g).unwrap();r.start=Some(Box::new(g.clone()));(g,r)}).collect();
            let mut frame=0u64;let mut seq=[0u64;2];
            for turn in ["at the start","after a Continue","in Freeplay","after a rejoin","after a Restart"]{
                if turn=="in Freeplay"{
                    for slot in 0..2u8{frame+=1;seq[slot as usize]+=1;
                        for (g,r) in &mut games{g.won=true;assert_eq!(r.apply(g,&Frame{number:frame,actions:vec![input(slot,seq[slot as usize],Action::Freeplay)]}).unwrap(),vec![true],"{name} {turn}");}}
                    assert!(games.iter().all(|(g,_)|g.freeplay),"{name}");
                }else if turn=="after a rejoin"{
                    // The guest comes back with a new game of their own and the host's state.
                    let known=crate::saved_state::known(&games[0].1).unwrap();let plain=crate::saved_state::bytes(&games[0].0,&games[0].1,&known).unwrap();
                    let packed=crate::saved_state::pack(&plain,&known.hash).unwrap();
                    let start=games[1].1.start.clone().unwrap();let mut g=(*start).clone();let mut r=Replica::new(vec![0,1]).unwrap();r.heroes=games[1].1.heroes.clone();
                    r.prepare(&mut g).unwrap();r.start=Some(start);
                    assert!(States::default().load(&mut g,&mut r,frame,&packed),"{name} {turn}");games[1]=(g,r);
                    assert_eq!(games[0].1.digest(&games[0].0),games[1].1.digest(&games[1].0),"{name} {turn}");
                }else if turn!="at the start"{
                    // (No Continue in the modes that have none.)
                    if turn=="after a Continue"&&!{games[0].0.game_over=true;let on=games[0].0.continue_enabled();games[0].0.game_over=false;on}{continue;}
                    let again=if turn=="after a Continue"{Action::Continue}else{Action::Restart};
                    frame+=1;seq[0]+=1;
                    for (g,r) in &mut games{g.game_over=true;assert_eq!(r.apply(g,&Frame{number:frame,actions:vec![input(0,seq[0],again.clone())]}).unwrap(),vec![true],"{name} {turn}");}
                    if again==Action::Restart{for (g,_) in &games{assert!(g.towers.is_empty());}}
                }
                for (me,(g,_)) in games.iter_mut().enumerate(){
                    g.coop_project_cash(me as u8);
                    for (kind,want) in [("DartMonkey",prices[0]),("WizardMonkey",prices[1]),("Quincy",prices[2])]{assert_eq!(price(g,kind),(want,want),"{name} {turn}: player {me}'s {kind}");}
                    g.coop_restore_cash();
                }
                let Some(alone)=alone else{continue};if name=="CHIMPS"&&["in Freeplay","after a rejoin"].contains(&turn){continue;} // (Its first towers still stand there: it sells nothing.)
                for slot in 0..2u8{
                    let mut step=|games:&mut Vec<(Game,Replica)>,a:Action,ok:bool|->f64{
                        frame+=1;seq[slot as usize]+=1;
                        let paid:Vec<f64>=games.iter_mut().map(|(g,r)|{
                            let before=g.coop_wallets.as_ref().unwrap().balances[slot as usize];
                            assert_eq!(r.apply(g,&Frame{number:frame,actions:vec![input(slot,seq[slot as usize],a.clone())]}).unwrap(),vec![ok],"{name} {turn}: player {slot} {a:?}");
                            before-g.coop_wallets.as_ref().unwrap().balances[slot as usize]}).collect();
                        assert_eq!(paid[0],paid[1],"{name}: both games");assert_eq!(games[0].1.digest(&games[0].0),games[1].1.digest(&games[1].0),"{name} {turn}");paid[0]};
                    assert_eq!(step(&mut games,Action::Place{kind:"DartMonkey".into(),at:at[slot as usize]},true),prices[0],"{name} {turn}: player {slot} pays");
                    let tower=games[0].0.towers.last().unwrap().id;
                    assert_eq!(step(&mut games,Action::Upgrade{tower,path:0},true),prices[3],"{name} {turn}: player {slot}'s upgrade");
                    assert_eq!([prices[0],prices[3]],[alone[0],alone[1]]);
                    // (CHIMPS sells nothing.)
                    let back=-step(&mut games,Action::Sell{tower},name!="CHIMPS");
                    assert_eq!(back,if name=="CHIMPS"{0.0}else{alone[2]},"{name} {turn}: player {slot}'s sale");assert_eq!(back>0.0,name!="CHIMPS");
                }
            }
        }}
        assert_eq!(modes,14);
    }
    fn g_locked(kind:&str,g:&Game)->bool{g.locked.iter().any(|l|l==kind)||!g.shop.iter().any(|s|s.id==kind)}
    /// Co-op soak (tools/coop_soak, 2026-12-21): each player's game was built with their own hero in
    /// the shop's hero slot, and Game::new orders tower definitions by shop position, so a hero's
    /// definition index differed between two players with different heroes: the first hero placed
    /// put the match out of sync (resyncs, then the guest out). The data is now built without
    /// the player's hero (main.rs, coop_soak::build_game) and the hero put in the shop after.
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn players_with_different_heroes_have_the_same_tower_definitions(){
        let root=std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"),"/../local_extracted"));
        let json=std::fs::read_to_string(root.join("game/game.json")).unwrap();
        let built=|hero:Option<&str>,local:Option<&str>|{let mut g=Game::new(crate::game_data_with(root,&json,hero,"MonkeyMeadow",false,false));if let Some(h)=local{g.coop_local_hero(h);}g};
        let names=|g:&Game|g.tower_defs.iter().map(|(n,_)|n.clone()).collect::<Vec<_>>();
        let hero_slot=|g:&Game|g.shop.iter().find(|s|s.hero).map(|s|s.id.clone());
        // (What it was: the definitions in another order for each hero.)
        assert_ne!(names(&built(Some("StrikerJones"),None)),names(&built(Some("Adora"),None)));
        let (a,b)=(built(None,Some("StrikerJones")),built(None,Some("Adora")));
        assert_eq!(names(&a),names(&b),"the same definitions in the same order");
        assert_eq!((hero_slot(&a).as_deref(),hero_slot(&b).as_deref()),(Some("StrikerJones"),Some("Adora")),"each player's own hero in their shop");
        // Placing either hero: the same definition on both machines.
        let mut r=Replica::new(vec![0,1]).unwrap();r.heroes[0]=Some("StrikerJones".into());r.heroes[1]=Some("Adora".into());
        let (mut a,mut b)=(a,b);a.cash=1e6;b.cash=1e6;a.freeplay_seed=7;b.freeplay_seed=7;
        let mut rb=Replica::new(vec![0,1]).unwrap();rb.heroes=r.heroes.clone();r.prepare(&mut a).unwrap();rb.prepare(&mut b).unwrap();
        let at=free_spot(&mut a,"StrikerJones",150.0);
        let frame=Frame{number:1,actions:vec![input(0,1,Action::Place{kind:"StrikerJones".into(),at})]};
        assert_eq!(r.apply(&mut a,&frame).unwrap(),vec![true]);assert_eq!(rb.apply(&mut b,&frame).unwrap(),vec![true]);
        assert_eq!(r.digest(&a),rb.digest(&b));
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn players_looks_change_nothing_in_the_match(){
        let root=std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"),"/../local_extracted"));
        let run=|ids:Vec<Vec<String>>|{
            let mut g=tests_support::game();g.freeplay_seed=7;g.bloon_looks=std::sync::Arc::new(crate::trophy_cosmetics::BloonLooks::new(root,ids.clone()));
            // (Their items for towers and Powers too: they were in each player's game data, and the match's starts differed.)
            let slots:Vec<_>=ids.iter().zip(0u8..).map(|(i,s)|(Some(s),i.as_slice())).collect();
            let looks=crate::trophy_cosmetics::MatchLooks::of_players(&g.dress.looks,root,&slots);
            assert_eq!(looks.players.len(),ids.iter().filter(|i|!i.is_empty()).count());g.wear_looks(looks);
            let mut r=Replica::new(vec![0,1]).unwrap();r.prepare(&mut g).unwrap();
            r.start=Some(Box::new(g.clone()));let start=crate::saved_state::known(&r).unwrap().hash;
            // (A BAD's children keep its number, theirs too; a boss's own ones are plain.)
            let [bad,boss,moab]=["Bad","Bloonarius1","Moab"].map(|n|g.kind_for_test(n));
            g.spawn_emitted(bad,0);g.bloons[0].emission=5;g.bloons[0].look=Some(5);
            for _ in 0..3{while let Some(i)=g.bloons.iter().position(|b|g.defs[b.kind].tags.iter().any(|t|t=="Moabs")){let hp=g.bloons[i].hp;g.hurt_for_test(i,hp);}}
            assert!(g.bloons.len()>20&&g.bloons.iter().all(|b|(b.emission,b.look)==(5,Some(5))),"{:?}",g.bloons.iter().map(|b|b.look).collect::<Vec<_>>());
            g.bloons.clear();
            let child=g.spawn_boss_child_for_test(bad,boss);
            assert_eq!(g.bloons.iter().find(|b|b.id==child).map(|b|(b.emission,b.look)),Some((0,None)));
            g.bloons.clear();
            // A round's own bloons have their places in its list (a later group can start before the one ahead of it has ended).
            g.round=44;g.start_round();let mut seen=std::collections::BTreeMap::new();
            for _ in 0..1200{g.step();for b in &g.bloons{seen.entry(b.id).or_insert(b.look);}}
            let numbers:Vec<_>=seen.values().filter_map(|l|*l).collect();
            assert!(numbers.len()>25&&numbers[..25].iter().enumerate().all(|(i,&n)|n==i as i32)&&numbers.windows(2).skip(25).all(|n|n[1]==n[0]+1),"{numbers:?}");
            let digest=g.coop_digest();g.bloons.clear();
            for i in 0..4{g.spawn_emitted(moab,0);let b=g.bloons.last_mut().unwrap();b.look=Some(i);}
            (start,digest,g.bloons.iter().map(|b|g.bloon_model(b).map(str::to_owned)).collect::<Vec<_>>())
        };
        let sepia=["BloonsAllMOABSepia","TowerProjectileMortarSnow","TEAMPU-Snowflakes","GameUIPowerSkinRoadSpikesFlowerPatch"].map(str::to_owned).to_vec();
        let (plain,one,other)=(run(vec![vec![],vec![]]),run(vec![sepia.clone(),vec![]]),run(vec![vec![],sepia]));
        let again=run(vec![vec![],vec![]]);assert_eq!((plain.0,plain.1),(again.0,again.1),"the same game twice");
        assert_eq!((plain.0,plain.1),(one.0,one.1));assert_eq!((plain.0,plain.1),(other.0,other.1));
        if root.join("models/bloons/MoabSepia/meta.json").is_file(){assert!(plain.2!=one.2&&one.2!=other.2&&plain.2!=other.2,"{:?}",one.2);}
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn freeplay_starts_once_every_player_has_pressed_it(){
        let mut g=tests_support::game();let mut r=Replica::new(vec![0,1]).unwrap();
        assert_eq!(r.apply(&mut g,&Frame{number:1,actions:vec![input(0,1,Action::Freeplay)]}).unwrap(),vec![false],"only after a win");
        g.won=true;
        assert_eq!(r.apply(&mut g,&Frame{number:2,actions:vec![input(0,2,Action::Freeplay),input(0,3,Action::Freeplay)]}).unwrap(),vec![true,false]);
        assert!(!g.freeplay&&r.freeplay_confirmed[0]);
        assert_eq!(r.apply(&mut g,&Frame{number:3,actions:vec![input(1,1,Action::Freeplay)]}).unwrap(),vec![true]);
        assert!(g.freeplay,"the last press starts it for everyone");
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn freeplay_does_not_wait_for_a_disconnected_player(){
        let mut g=tests_support::game();let mut r=Replica::new(vec![0,1,2]).unwrap();g.won=true;
        assert_eq!(r.apply(&mut g,&Frame{number:1,actions:vec![input(1,1,Action::Freeplay)]}).unwrap(),vec![true]);
        assert_eq!(r.freeplay_without(&g,1,&[0]),None,"player 2 hasn't pressed it");
        assert_eq!(r.apply(&mut g,&Frame{number:2,actions:vec![input(2,1,Action::Freeplay)]}).unwrap(),vec![true]);
        assert_eq!((r.freeplay_without(&g,1,&[]),r.freeplay_without(&g,2,&[0]),r.freeplay_without(&g,1,&[0])),(None,None,Some(0)));
        let without=|slot|Action::FreeplayWithout{slot};
        assert_eq!(r.apply(&mut g,&Frame{number:3,actions:vec![input(1,2,without(1))]}).unwrap(),vec![false],"nobody disconnected was named");
        assert_eq!(r.apply(&mut g,&Frame{number:4,actions:vec![input(1,3,without(0))]}).unwrap(),vec![true]);
        assert!(g.freeplay);
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn a_power_tower_acts_at_the_next_step_and_belongs_to_its_user(){
        let mut g=tests_support::game();let mut r=Replica::new(vec![0,1]).unwrap();r.prepare(&mut g).unwrap();
        assert!(g.power_usable("BananaFarmer",&serde_json::Value::Null));
        r.powers.insert("BananaFarmer".into(),serde_json::Value::Null);
        let [a,_]=spots();
        assert!(r.begin(&mut g,&Frame{number:1,actions:vec![input(1,1,Action::Power{id:"BananaFarmer".into(),at:a})]}).unwrap()[0]);
        assert!(g.towers.is_empty(),"queued until the step");
        while r.active(){r.step(&mut g);}
        let t=g.towers.iter().find(|t|t.sub.is_none()).expect("the farmer");
        assert!(r.owns(1,t.id));assert_eq!(g.coop_wallets.as_ref().unwrap().owners.get(&t.id),Some(&1));
    }
    /// An Insta Monkey stands for its player only where the room has them: every client refuses it under Simple, All
    /// Powers and None, and in CHIMPS.
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn insta_monkeys_need_the_rooms_rule(){
        use rrbtd6_coop::{POWERS_INSTAS,POWERS_OFF,POWERS_ON,POWERS_UTILITY};
        let [a,b]=spots();
        let insta=|tiers,at|Action::Insta{kind:"DartMonkey".into(),tiers,at};
        for (rule,ok) in [(POWERS_UTILITY,false),(POWERS_ON,false),(POWERS_OFF,false),(POWERS_INSTAS,true)]{
            let mut g=tests_support::game();g.cash=2000.0;g.powers_rule=rule;
            let mut r=Replica::new(vec![0,1]).unwrap();r.prepare(&mut g).unwrap();
            let before=g.coop_wallets.as_ref().unwrap().balances;
            assert_eq!(r.apply(&mut g,&Frame{number:1,actions:vec![input(1,1,insta([0,2,4],a)),input(0,1,insta([3,3,0],b))]}).unwrap(),vec![ok,false],"rule {rule}");
            assert_eq!(g.towers.len(),ok as usize);
            if ok{
                assert_eq!(g.towers[0].tiers,[0,2,4]);
                assert!(r.owns(1,g.towers[0].id)&&!r.owns(0,g.towers[0].id));
                assert_eq!(g.coop_wallets.as_ref().unwrap().balances,before,"it cost nobody anything");
                assert_eq!((g.coop_stats[0].instas,g.coop_stats[1].instas),(0,1));
            }
        }
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn free_towers_belong_to_their_player(){
        let mut g=tests_support::game();g.cash=2000.0;let mut r=Replica::new(vec![0,1]).unwrap();r.prepare(&mut g).unwrap();
        g.coop_free[1].push(("DartMonkey".into(),1));
        let [a,b]=spots();
        assert_eq!(r.apply(&mut g,&Frame{number:1,actions:vec![input(0,1,Action::Place{kind:"DartMonkey".into(),at:a}),input(1,1,Action::Place{kind:"DartMonkey".into(),at:b})]}).unwrap(),vec![true,true]);
        let w=g.coop_wallets.as_ref().unwrap();
        assert!(w.balances[0]<1000.0,"player 1 pays");assert_eq!(w.balances[1],1000.0,"player 2's free Dart");
        assert!(g.coop_free[1].iter().all(|(_,n)|*n==0));
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn autoplay_is_on_while_any_connected_players_switch_is(){
        let mut g=tests_support::game();g.cash=650.0;let mut r=Replica::new(vec![0,1]).unwrap();r.prepare(&mut g).unwrap();
        r.apply(&mut g,&Frame{number:1,actions:vec![input(0,1,Action::AutoStart{value:false})]}).unwrap();
        assert!(r.autoplay_on(),"the other's is still on");
        assert_eq!(r.away_change(0,&[1]),Some((1,true)));
        assert_eq!(r.away_change(1,&[1]),None,"not by the one who is gone");
        r.apply(&mut g,&Frame{number:2,actions:vec![input(0,2,Action::Away{slot:1,away:true})]}).unwrap();
        assert!(!r.autoplay_on(),"a disconnected player's doesn't count");
        assert_eq!(r.away_change(0,&[1]),None);
        r.apply(&mut g,&Frame{number:3,actions:vec![input(0,3,Action::Away{slot:1,away:false})]}).unwrap();
        assert!(r.autoplay_on());
        r.apply(&mut g,&Frame{number:4,actions:vec![input(1,1,Action::Leave)]}).unwrap();
        assert!(!r.autoplay_on(),"nor a leaver's");
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn a_restart_and_a_continue_name_the_presser_for_the_others_popups(){
        let mut g=tests_support::game();g.cash=0.0;g.coop_init_cash(vec![0,1]).unwrap();let mut r=Replica::new(vec![0,1]).unwrap();
        r.start=Some(Box::new(g.clone()));
        g.game_over=true;r.apply(&mut g,&Frame{number:1,actions:vec![input(1,1,Action::Continue)]}).unwrap();
        g.game_over=true;r.apply(&mut g,&Frame{number:2,actions:vec![input(0,1,Action::Restart)]}).unwrap();
        assert_eq!(r.resumed,vec![(1,true),(0,false)]);
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn a_restart_puts_everyone_back_at_the_start(){
        let mut g=tests_support::game();g.cash=650.0;let mut r=Replica::new(vec![0,1]).unwrap();r.prepare(&mut g).unwrap();
        r.start=Some(Box::new(g.clone()));let start=g.coop_digest();
        let [a,_]=spots();
        r.apply(&mut g,&Frame{number:1,actions:vec![input(0,1,Action::Place{kind:"DartMonkey".into(),at:a})]}).unwrap();
        assert_eq!(g.towers.len(),1);
        assert_eq!(r.apply(&mut g,&Frame{number:2,actions:vec![input(1,1,Action::Restart)]}).unwrap(),vec![false],"only after a defeat");
        g.game_over=true;
        assert_eq!(r.apply(&mut g,&Frame{number:3,actions:vec![input(1,2,Action::Restart)]}).unwrap(),vec![true]);
        assert!(g.towers.is_empty()&&!g.game_over&&r.owners.is_empty()&&r.restarted);
        assert_ne!(g.coop_digest(),start,"the frame's steps ran on the new game");
        assert_eq!(r.frame,3,"the frames go on");
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn a_continue_replays_the_lost_round_for_everyone_and_splits_its_cash(){
        let mut g=tests_support::game();g.cash=0.0;g.coop_init_cash(vec![0,1]).unwrap();let mut r=Replica::new(vec![0,1]).unwrap();
        assert_eq!(r.apply(&mut g,&Frame{number:1,actions:vec![input(1,1,Action::Continue)]}).unwrap(),vec![false],"only after a defeat");
        g.round=30;g.round_active=true;g.lives=0.0;g.game_over=true;
        assert_eq!(r.apply(&mut g,&Frame{number:2,actions:vec![input(1,2,Action::Continue),input(0,1,Action::Continue)]}).unwrap(),vec![true,false]);
        assert!(!g.game_over&&!g.round_active&&g.round==30);
        assert_eq!(g.coop_wallets.as_ref().unwrap().balances[..2],[1000.0,1000.0],"200 x 10, shared");
        assert_eq!(r.continues,vec![(1,200)],"only the applied Continue's presser pays");
    }
    /// Continue with seats left out or in another order, and after a player left for good: the same for whoever presses (slot 0 is always in the match's start), its cash for those still in.
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn a_continue_works_for_any_seats_and_after_a_player_left(){
        for (seats,left) in [(vec![0u8,3],None),(vec![2,0],None),(vec![0,1,2],Some(0u8)),(vec![0,1,2],Some(2)),(vec![0,1,2,3],Some(1))]{
            for &by in seats.iter().filter(|s|Some(**s)!=left){
                let mut g=tests_support::game();g.cash=0.0;let full=g.lives;let mut r=Replica::new(seats.clone()).unwrap();r.prepare(&mut g).unwrap();
                let mut n=1;let mut said=|r:&mut Replica,g:&mut Game,i:Vec<Input>|{let ok=r.apply(g,&Frame{number:n,actions:i}).unwrap();n+=1;ok};
                if let Some(l)=left{said(&mut r,&mut g,vec![input(l,1,Action::Leave)]);}
                let had=g.coop_wallets.as_ref().unwrap().balances;
                g.round=30;g.round_active=true;g.lives=0.0;g.game_over=true;
                assert_eq!(said(&mut r,&mut g,vec![input(by,1,Action::Continue)]),vec![true],"{seats:?} without {left:?}, by {by}");
                assert!(!g.game_over&&g.round==30&&g.lives==full);
                let now=g.coop_wallets.as_ref().unwrap().balances;let stay:Vec<u8>=seats.iter().copied().filter(|s|Some(*s)!=left).collect();
                for &s in &stay{assert_eq!(now[s as usize]-had[s as usize],2000.0/stay.len() as f64,"{seats:?} without {left:?}, by {by}: player {s}");}
                assert_eq!(r.continues,vec![(by,200)]);
            }
        }
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn ownership_survives_swap_remove_and_unowned_actions_are_rejected(){
        let mut g=tests_support::game();let mut r=Replica::new(vec![0,1]).unwrap();let p=spots();
        assert_eq!(r.apply(&mut g,&Frame{number:1,actions:(0..2).map(|s|input(s,1,Action::Place{kind:"DartMonkey".into(),at:p[s as usize]})).collect()}).unwrap(),vec![true,true]);
        let host=g.towers[0].id;let guest=g.towers[1].id;
        assert_eq!(r.apply(&mut g,&Frame{number:2,actions:vec![input(1,2,Action::Sell{tower:host}),input(1,3,Action::Upgrade{tower:host,path:0}),input(0,2,Action::Sell{tower:host})]}).unwrap(),vec![false,false,true]);
        assert_eq!(g.towers[0].id,guest);assert!(r.owns(1,guest));
        assert_eq!(r.apply(&mut g,&Frame{number:3,actions:vec![input(1,4,Action::Upgrade{tower:guest,path:0})]}).unwrap(),vec![true]);
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn tower_settings_apply_only_to_the_owners_towers(){
        let mut g=tests_support::game();let mut r=Replica::new(vec![0,1]).unwrap();let p=spots();
        assert_eq!(r.apply(&mut g,&Frame{number:1,actions:(0..2).map(|s|input(s,1,Action::Place{kind:"DartMonkey".into(),at:p[s as usize]})).collect()}).unwrap(),vec![true,true]);
        let host=g.towers[0].id;
        let set=|tower,change|Action::Tower{tower,change};
        assert_eq!(r.apply(&mut g,&Frame{number:2,actions:vec![
            input(1,2,set(host,TowerChange::CamoPriority(true))),
            input(0,2,set(host,TowerChange::CamoPriority(true))),
            input(0,3,set(host,TowerChange::Hand{left:true})),
            input(0,4,set(host,TowerChange::LeftTarget(31))),
        ]}).unwrap(),vec![false,true,true,false]);
        assert!(g.towers[0].camo_prio&&g.towers[0].flip);
    }
    /// The bounty hunter toggle: its owner only, only while a Desperado can target marked bloons, and the same for both players.
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn the_bounty_hunter_toggle_is_the_same_for_both_players(){
        let mut both:Vec<(Game,Replica)>=(0..2).map(|_|(tests_support::game(),Replica::new(vec![0,1]).unwrap())).collect();
        let p=spots();
        let mut seen=vec![];
        for (g,r) in both.iter_mut(){
            let mut out=vec![];
            out.push(r.apply(g,&Frame{number:1,actions:(0..2).map(|s|input(s,1,Action::Place{kind:"Desperado".into(),at:p[s as usize]})).collect()}).unwrap());
            let (host,guest)=(g.towers[0].id,g.towers[1].id);
            let on=|tower|Action::Tower{tower,change:TowerChange::MarkedPriority(true)};
            out.push(r.apply(g,&Frame{number:2,actions:vec![input(0,2,on(host)),input(1,2,on(guest))]}).unwrap());
            g.towers[0].tiers=[0,4,0];
            out.push(r.apply(g,&Frame{number:3,actions:vec![input(1,3,on(host)),input(0,3,on(host)),input(1,4,on(guest))]}).unwrap());
            seen.push((out,g.towers.iter().map(|t|t.marked_prio).collect::<Vec<_>>()));
        }
        assert_eq!(seen[0],seen[1]);
        assert_eq!(seen[0],(vec![vec![true,true],vec![false,false],vec![false,true,true]],vec![true,true]));
    }
    fn free_spot(g:&Game,kind:&str,d:f32)->[f32;2]{
        let def=g.tower_defs.iter().position(|(n,_)|n==kind).unwrap();
        (0..40).map(|k|g.track.pos((d+25.0*k as f32)%g.track.length())).flat_map(|c|[24.0f32,34.0,44.0,60.0].into_iter().flat_map(move|r|(0..24).map(move|k|{let a=k as f32/24.0*std::f32::consts::TAU;[c[0]+r*a.cos(),c[1]+r*a.sin()]}))).find(|&p|g.can_place(def,p)).unwrap()
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn each_player_places_only_their_own_hero_once(){
        let mut g=tests_support::game();let mut r=Replica::new(vec![0,1]).unwrap();
        r.heroes[0]=Some("Quincy".into());r.heroes[1]=Some("Quincy".into());
        let place=|k:&str,at|Action::Place{kind:k.into(),at};
        let a=free_spot(&g,"Quincy",120.0);
        assert_eq!(r.apply(&mut g,&Frame{number:1,actions:vec![input(1,1,place("Gwendolin",a)),input(0,1,place("Quincy",a))]}).unwrap(),vec![false,true]);
        let b=free_spot(&g,"Quincy",260.0);
        assert_eq!(r.apply(&mut g,&Frame{number:2,actions:vec![input(0,2,place("Quincy",b)),input(1,2,place("Quincy",b))]}).unwrap(),vec![false,true]);
        let c=free_spot(&g,"Quincy",380.0);
        assert_eq!(r.apply(&mut g,&Frame{number:3,actions:vec![input(1,3,place("Quincy",c))]}).unwrap(),vec![false]);
        assert_eq!(g.towers.iter().filter(|t|g.hero_def(t.def).is_some()).count(),2);
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn a_paragon_takes_every_players_towers_of_its_kind_and_its_buyer_pays(){
        let mut g=tests_support::game();let mut r=Replica::new(vec![0,1]).unwrap();
        let mut frame=0;let mut seq=[0u64;2];
        let mut act=|g:&mut Game,r:&mut Replica,slot:u8,a:Action|{frame+=1;seq[slot as usize]+=1;r.apply(g,&Frame{number:frame,actions:vec![input(slot,seq[slot as usize],a)]}).unwrap()[0]};
        let mut ids=Vec::new();
        for (k,slot) in [(0,0u8),(1,0),(2,1)]{
            let at=free_spot(&g,"DartMonkey",150.0+110.0*k as f32);
            assert!(act(&mut g,&mut r,slot,Action::Place{kind:"DartMonkey".into(),at}));
            let t=g.towers.len()-1;let mut tiers=[0u8;3];tiers[k]=5;g.towers[t].tiers=tiers;ids.push(g.towers[t].id);
        }
        // Not the owner: refused. The owner: every Dart Monkey is sacrificed, whoever's it was.
        assert!(!act(&mut g,&mut r,0,Action::Paragon{tower:ids[2],extra:0.0}));
        let before=g.coop_wallets.as_ref().unwrap().balances;
        assert!(act(&mut g,&mut r,1,Action::Paragon{tower:ids[2],extra:0.0}));
        let after=g.coop_wallets.as_ref().unwrap().balances;
        assert_eq!(after[0],before[0]);assert!(after[1]<before[1]);
        assert_eq!(g.towers.iter().filter(|t|t.sub.is_none()).map(|t|t.id).collect::<Vec<_>>(),vec![ids[2]]);
        assert!(g.towers[0].paragon.is_some());assert!(r.owns(1,ids[2]));assert!(!r.owns(0,ids[0]));
    }
    /// MonkeyTemple.StartSacrifice (VERIFIED-DECOMP @0x180d43510): the towers in range go whoever
    /// owns them (each destroyed as its owner's, Simulation.DestroyTower(tower, tower.owner)), so a
    /// teammate's tower is sacrificed too; the ownership map drops it and two clients agree.
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn a_sun_temple_sacrifices_a_teammates_tower_in_range_and_clients_agree(){
        let mut ga=tests_support::game();let mut gb=tests_support::game();
        // (As a match does: the room's seed, and each client's prepare.)
        ga.freeplay_seed=1234567;gb.freeplay_seed=1234567;
        let (mut ra,mut rb)=(Replica::new(vec![0,1]).unwrap(),Replica::new(vec![0,1]).unwrap());
        ra.prepare(&mut ga).unwrap();rb.prepare(&mut gb).unwrap();
        let mut frame=0;let mut seq=[0u64;2];
        let mut act=|ga:&mut Game,gb:&mut Game,ra:&mut Replica,rb:&mut Replica,slot:u8,a:Action|{
            frame+=1;seq[slot as usize]+=1;let f=Frame{number:frame,actions:vec![input(slot,seq[slot as usize],a)]};
            let (x,y)=(ra.apply(ga,&f).unwrap()[0],rb.apply(gb,&f).unwrap()[0]);assert_eq!(x,y);
            assert_eq!(ra.digest(ga),rb.digest(gb),"clients disagree at frame {frame}");x};
        let sm=free_spot(&ga,"SuperMonkey",200.0);
        assert!(act(&mut ga,&mut gb,&mut ra,&mut rb,0,Action::Place{kind:"SuperMonkey".into(),at:sm}));
        let temple=ga.towers[0].id;
        for g in [&mut ga,&mut gb]{g.towers[0].tiers=[3,0,0];}
        // Player 1's Dart Monkey right beside it (well inside the temple's range).
        let dart_def=ga.tower_defs.iter().position(|(n,_)|n=="DartMonkey").unwrap();
        let at=(0..24).map(|k|{let a=k as f32/24.0*std::f32::consts::TAU;[sm[0]+22.0*a.cos(),sm[1]+22.0*a.sin()]}).find(|&p|ga.can_place(dart_def,p)).expect("a spot beside the Super Monkey");
        assert!(act(&mut ga,&mut gb,&mut ra,&mut rb,1,Action::Place{kind:"DartMonkey".into(),at}));
        let dart=ga.towers.iter().find(|t|t.def==dart_def).unwrap().id;
        assert!(ra.owns(1,dart));
        for g in [&mut ga,&mut gb]{if let Some(w)=g.coop_wallets.as_mut(){w.balances[0]=1e6;}}
        assert!(act(&mut ga,&mut gb,&mut ra,&mut rb,0,Action::Upgrade{tower:temple,path:0}),"the Sun Temple upgrade");
        assert_eq!(ga.towers.iter().find(|t|t.id==temple).map(|t|t.tiers),Some([4,0,0]));
        assert!(ga.towers.iter().all(|t|t.id!=dart),"the teammate's Dart Monkey was sacrificed");
        assert!(!ra.owns(1,dart)&&!rb.owns(1,dart),"and is gone from the ownership map");
        assert!(ra.owns(0,temple));
        // Play on: both clients stay together.
        assert!(act(&mut ga,&mut gb,&mut ra,&mut rb,1,Action::StartRound));
        for _ in 0..60{act(&mut ga,&mut gb,&mut ra,&mut rb,0,Action::Speed{value:1});}
    }
    /// A Custom room's maximums are each player's own (Simulation.DistributeInventory), for the newest towers too.
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn a_rooms_tower_limits_are_each_players_own(){
        for kind in ["DartMonkey","BeastHandler","Bloonscrapper"]{
            let mut g=tests_support::game();g.freeplay_seed=1234567;g.cash=1e6;
            let rules=rrbtd6_coop::Challenge{towers:vec![rrbtd6_coop::ChallengeTower{tower:kind.into(),max:1,blocked:[0,5,0]}],..Default::default()};
            g.challenge=Some(std::sync::Arc::new(rules));
            let mut r=Replica::new(vec![0,1]).unwrap();r.prepare(&mut g).unwrap();
            let mut n=0;
            let mut place=|g:&mut Game,slot:u8,seq:u64,d:f32|{n+=1;let at=free_spot(g,kind,d);
                r.apply(g,&Frame{number:n,actions:vec![input(slot,seq,Action::Place{kind:kind.into(),at})]}).unwrap()[0]};
            assert!(place(&mut g,0,1,150.0),"{kind}: the first player's one");
            assert!(place(&mut g,1,1,300.0),"{kind}: the second player's one");
            assert!(!place(&mut g,0,2,450.0)&&!place(&mut g,1,2,600.0),"{kind}: no second one for either");
        }
    }
    /// A Custom room whose rules leave a player's hero out: that player can't place it (the
    /// challenge's SetTowerMaxes, Game::challenge_room), while the hero the rules list can be.
    /// Their hero isn't switched for them (the hero selection's decompile isn't dumped).
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn a_hero_the_room_rules_leave_out_cant_be_placed(){
        let mut g=tests_support::game();g.freeplay_seed=1234567;
        let tower=|t:&str|rrbtd6_coop::ChallengeTower{tower:t.into(),max:-1,blocked:[0;3]};
        let rules=rrbtd6_coop::Challenge{towers:vec![tower("DartMonkey"),tower("Adora")],..Default::default()};
        assert!(rules.excludes_hero("Quincy")&&!rules.excludes_hero("Adora"));
        g.challenge=Some(std::sync::Arc::new(rules));
        let mut r=Replica::new(vec![0,1]).unwrap();r.heroes[0]=Some("Quincy".into());r.heroes[1]=Some("Adora".into());r.prepare(&mut g).unwrap();
        let place=|g:&mut Game,r:&mut Replica,frame:u64,slot:u8,kind:&str,d:f32|{let at=free_spot(g,kind,d);
            r.apply(g,&Frame{number:frame,actions:vec![input(slot,1,Action::Place{kind:kind.into(),at})]}).unwrap()[0]};
        assert!(!place(&mut g,&mut r,1,0,"Quincy",150.0),"an excluded hero can't be placed");
        assert!(g.towers.is_empty());
        assert!(place(&mut g,&mut r,2,1,"Adora",300.0),"the hero the rules list can");
    }
    /// Every player's end screen (its callouts) has the same numbers for everyone: the placements per
    /// set counted a hero only in the game of the player whose shop holds it (soak 2026-12-23).
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn everyone_counts_every_players_hero(){
        let games=["Quincy","Adora"].map(|own|{
            let mut g=tests_support::game();g.freeplay_seed=1234567;g.coop_local_hero(own);
            let mut r=Replica::new(vec![0,1]).unwrap();r.heroes[0]=Some("Quincy".into());r.heroes[1]=Some("Adora".into());r.prepare(&mut g).unwrap();
            for (slot,kind,d) in [(0u8,"Quincy",150.0),(1,"Adora",300.0)]{
                let at=free_spot(&g,kind,d);
                assert!(r.apply(&mut g,&Frame{number:slot as u64+1,actions:vec![input(slot,1,Action::Place{kind:kind.into(),at})]}).unwrap()[0]);
            }
            g.coop_stats.map(|s|s.sets)
        });
        assert_eq!(games[0],games[1]);assert_eq!((games[0][0][4],games[0][1][4]),(1,1));
    }
    /// DistributeXpToHeroes (VERIFIED-DECOMP @0x180b45920): each Hero gets the round's XP divided
    /// by the number of Heroes in the game, every player's counted. Two players' Quincys each get
    /// half of what one Quincy (the other player heroless) does for the same round.
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn the_round_xp_is_split_between_every_players_hero(){
        fn quincy_xp(players:&[u8])->Vec<f32>{
            let mut g=tests_support::game();g.freeplay_seed=1234567;
            // (Always a two-player match; `players` are those who place a hero.)
            let mut r=Replica::new(vec![0,1]).unwrap();
            for &s in players{r.heroes[s as usize]=Some("Quincy".into());}
            r.prepare(&mut g).unwrap();
            let mut frame=0;let mut seq=[0u64;2];
            for (k,&slot) in players.iter().enumerate(){
                let at=free_spot(&g,"Quincy",120.0+150.0*k as f32);
                frame+=1;seq[slot as usize]+=1;
                assert_eq!(r.apply(&mut g,&Frame{number:frame,actions:vec![input(slot,seq[slot as usize],Action::Place{kind:"Quincy".into(),at})]}).unwrap(),vec![true]);
            }
            frame+=1;seq[0]+=1;r.apply(&mut g,&Frame{number:frame,actions:vec![input(0,seq[0],Action::StartRound)]}).unwrap();
            while g.round==0&&frame<20_000{frame+=1;r.apply(&mut g,&Frame{number:frame,actions:Vec::new()}).unwrap();}
            assert_eq!(g.round,1,"the first round ended");
            g.towers.iter().filter(|t|t.sub.is_none()).map(|t|t.xp).collect()
        }
        let solo=quincy_xp(&[0]);let pair=quincy_xp(&[0,1]);
        assert_eq!(solo.len(),1);assert_eq!(pair.len(),2);
        assert!(solo[0]>0.0,"the round gave XP");
        for x in pair{assert_eq!(x.to_bits(),(solo[0]/2.0).to_bits(),"each of two heroes gets half: {x} vs {}",solo[0]);}
    }
    /// TowerManager.GetZoneDiscount (VERIFIED-DECOMP 58.2 @0x180e23e90): a DiscountZone with
    /// dontAffectOthersInCoop counts only for its tower's owner. Rosalia at level 20: her aircraft
    /// discount (not own-only) takes 10% off both players' Heli Pilots alike; her Anti-Bloon
    /// discount (own-only) takes 30% off The Anti-Bloon for her owner's Super Monkey only.
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn an_own_only_discount_helps_only_its_towers_owner(){
        let mut g=tests_support::game();g.freeplay_seed=1234567;
        let mut r=Replica::new(vec![0,1]).unwrap();r.heroes[0]=Some("Rosalia".into());r.prepare(&mut g).unwrap();
        let mut frame=0;let mut seq=[0u64;2];
        let mut act=|g:&mut Game,r:&mut Replica,slot:u8,a:Action|{frame+=1;seq[slot as usize]+=1;r.apply(g,&Frame{number:frame,actions:vec![input(slot,seq[slot as usize],a)]}).unwrap()[0]};
        let at=free_spot(&g,"Rosalia",200.0);
        assert!(act(&mut g,&mut r,0,Action::Place{kind:"Rosalia".into(),at}));
        let ros=g.towers.len()-1;
        let Some(key)=g.tower_tiers[g.towers[ros].def].as_ref().unwrap().tiers.iter().find(|(_,t)|t.discount_zones.iter().any(|z|z.own_only)).map(|(k,_)|k.clone()) else{
            eprintln!("(no dontAffectOthersInCoop zone in this game data)");return;
        };
        let lv:u8=key[..key.len()-2].parse().unwrap();g.towers[ros].tiers=[lv,0,0];
        if let Some(w)=g.coop_wallets.as_mut(){w.balances=[1e7;4];}
        let near=|g:&Game,kind:&str|{let d=g.tower_defs.iter().position(|(n,_)|n==kind).unwrap();
            (1..40).flat_map(|k|(0..24).map(move|a|{let a=a as f32/24.0*std::f32::consts::TAU;[at[0]+(10.0+k as f32)*a.cos(),at[1]+(10.0+k as f32)*a.sin()]})).find(|&p|g.can_place(d,p)).unwrap()};
        let bal=|g:&Game,s:u8|g.coop_wallets.as_ref().unwrap().balances[s as usize];
        // The shared aircraft discount: the same price for both.
        let mut heli=[0.0;2];
        for slot in [0u8,1]{let p=near(&g,"HeliPilot");let b=bal(&g,slot);assert!(act(&mut g,&mut r,slot,Action::Place{kind:"HeliPilot".into(),at:p}));heli[slot as usize]=b-bal(&g,slot);}
        assert_eq!(heli[0],heli[1],"Rosalia's aircraft discount is everyone's: {heli:?}");
        // The own-only Anti-Bloon discount.
        let mut anti=[0.0;2];
        for slot in [0u8,1]{
            let p=near(&g,"SuperMonkey");
            assert!(act(&mut g,&mut r,slot,Action::Place{kind:"SuperMonkey".into(),at:p}));
            let t=g.towers.len()-1;g.towers[t].tiers=[0,4,0];let id=g.towers[t].id;
            let b=bal(&g,slot);assert!(act(&mut g,&mut r,slot,Action::Upgrade{tower:id,path:1}),"The Anti-Bloon for player {slot}");
            anti[slot as usize]=b-bal(&g,slot);
        }
        assert!(anti[0]<anti[1],"only Rosalia's owner gets the Anti-Bloon discount: {anti:?}");
    }
    /// TowerManager.IsTowerPathTierLocked (VERIFIED-DECOMP @0x180c2c9f0) asks the buyer's own
    /// TowerInventory: one of each tier 5 per player. Player 0 can't make a second Anti-Bloon;
    /// player 1 still can.
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn each_player_may_have_their_own_tier_five_of_a_kind(){
        let mut g=tests_support::game();g.freeplay_seed=1234567;
        let mut r=Replica::new(vec![0,1]).unwrap();r.prepare(&mut g).unwrap();
        if let Some(w)=g.coop_wallets.as_mut(){w.balances=[1e7;4];}
        let mut frame=0;let mut seq=[0u64;2];
        let mut act=|g:&mut Game,r:&mut Replica,slot:u8,a:Action|{frame+=1;seq[slot as usize]+=1;r.apply(g,&Frame{number:frame,actions:vec![input(slot,seq[slot as usize],a)]}).unwrap()[0]};
        let mut supers=Vec::new();
        for (k,slot) in [(0,0u8),(1,0),(2,1)]{
            let at=free_spot(&g,"SuperMonkey",120.0+120.0*k as f32);
            assert!(act(&mut g,&mut r,slot,Action::Place{kind:"SuperMonkey".into(),at}));
            let t=g.towers.len()-1;g.towers[t].tiers=[0,4,0];supers.push((slot,g.towers[t].id));
        }
        assert!(act(&mut g,&mut r,0,Action::Upgrade{tower:supers[0].1,path:1}),"player 0's first Anti-Bloon");
        assert!(!act(&mut g,&mut r,0,Action::Upgrade{tower:supers[1].1,path:1}),"not a second one for player 0");
        assert!(act(&mut g,&mut r,1,Action::Upgrade{tower:supers[2].1,path:1}),"player 1's own Anti-Bloon");
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn emotes_are_recorded_for_the_hud_and_change_nothing_else(){
        let mut g=tests_support::game();let mut r=Replica::new(vec![0,1]).unwrap();
        let cash=g.cash;
        assert_eq!(r.apply(&mut g,&Frame{number:1,actions:vec![input(1,1,Action::Emote{id:"EmoteBeggingMonkey".into()})]}).unwrap(),vec![true]);
        // An empty or odd id doesn't pass the frame check at all.
        assert!(r.apply(&mut g,&Frame{number:2,actions:vec![input(0,1,Action::Emote{id:String::new()})]}).is_err());
        assert_eq!(r.emotes,vec![(1,"EmoteBeggingMonkey".to_string())]);
        assert_eq!(g.cash,cash);assert!(g.towers.is_empty());
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn powers_are_used_by_id_and_recorded_for_the_users_profile(){
        let mut g=tests_support::game();let mut r=Replica::new(vec![0,1]).unwrap();
        r.powers.insert("Thrive".into(),serde_json::json!([{"type":"ThriveModel","cashScale":1.25}]));
        let at=g.track.pos(100.0);
        assert_eq!(r.apply(&mut g,&Frame{number:1,actions:vec![input(1,1,Action::Power{id:"Thrive".into(),at}),input(0,1,Action::Power{id:"Nope".into(),at})]}).unwrap(),vec![true,false]);
        assert_eq!(r.powers_used,vec![(1,"Thrive".to_string())]);assert_eq!(r.powers_count,[0,1,0,0],"kept for the end screens");
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn a_leaving_players_towers_and_cash_go_to_the_others(){
        let mut g=tests_support::game();g.cash=3000.0;let mut r=Replica::new(vec![0,1,2]).unwrap();
        let p=[free_spot(&g,"DartMonkey",150.0),free_spot(&g,"DartMonkey",300.0)];
        assert_eq!(r.apply(&mut g,&Frame{number:1,actions:vec![
            input(2,1,Action::Place{kind:"DartMonkey".into(),at:p[0]}),
        ]}).unwrap(),vec![true]);
        let q=free_spot(&g,"DartMonkey",300.0);
        assert_eq!(r.apply(&mut g,&Frame{number:2,actions:vec![input(2,2,Action::Place{kind:"DartMonkey".into(),at:q})]}).unwrap(),vec![true]);
        let ids:Vec<u64>=g.towers.iter().map(|t|t.id).collect();
        g.towers[1].invested+=500.0;
        let before=g.coop_wallets.as_ref().unwrap().balances;
        assert_eq!(r.apply(&mut g,&Frame{number:3,actions:vec![input(2,3,Action::Leave)]}).unwrap(),vec![true]);
        // By worth, most first, to the players left in order; the cash split evenly.
        assert!(r.owns(0,ids[1])&&r.owns(1,ids[0]));
        let w=g.coop_wallets.as_ref().unwrap();
        assert_eq!(w.players,vec![0,1]);assert_eq!(w.balances[2],0.0);
        assert_eq!(w.balances[0],before[0]+before[2]/2.0);
        // Nothing more from them.
        assert!(r.begin(&mut g,&Frame{number:4,actions:vec![input(2,4,Action::StartRound)]}).is_err());
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn invalid_batch_does_not_partially_apply(){
        let mut g=tests_support::game();let mut r=Replica::new(vec![0,1]).unwrap();let before=r.digest(&g);
        assert!(r.begin(&mut g,&Frame{number:1,actions:vec![input(0,1,Action::StartRound),input(1,2,Action::StartRound)]}).is_err());
        assert_eq!(r.digest(&g),before);assert!(!g.round_active);
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn donations_and_requests_are_ordered_and_do_not_repay_debt(){
        let mut g=tests_support::game();g.cash=650.0;let mut r=Replica::new(vec![0,1]).unwrap();r.prepare(&mut g).unwrap();
        g.coop_wallets.as_mut().unwrap().borrow(1,999,100.0,0.5);
        let actions=vec![input(0,1,Action::Donate{to:1,amount:100.0}),input(0,2,Action::Donate{to:1,amount:300.0}),input(1,1,Action::Donate{to:1,amount:1.0}),input(1,2,Action::Donate{to:3,amount:1.0}),input(1,3,Action::RequestCash),input(1,4,Action::RequestCash)];
        assert_eq!(r.apply(&mut g,&Frame{number:1,actions}).unwrap(),vec![true,false,false,false,true,false]);
        let w=g.coop_wallets.as_ref().unwrap();assert_eq!(w.balances,[225.0,525.0,0.0,0.0]);assert_eq!(w.debts,[0.0,100.0,0.0,0.0]);
        assert_eq!(r.requests,[None,Some(0),None,None]);
        let before=r.digest(&g);
        assert!(r.begin(&mut g,&Frame{number:2,actions:vec![input(0,3,Action::Donate{to:1,amount:f64::NAN})]}).is_err());assert_eq!(r.digest(&g),before);
    }
    /// Geraldo's Shooty Turret is a sub-tower with a panel of its own: its owner sells it and sets its targets, nobody else.
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn a_players_item_tower_is_sold_and_aimed_by_them_alone(){
        let mut g=tests_support::game();g.cash=100_000.0;let mut r=Replica::new(vec![0,1]).unwrap();r.heroes[0]=Some("Geraldo".into());
        let spot=free_spot(&g,"Geraldo",180.0);
        assert_eq!(r.apply(&mut g,&Frame{number:1,actions:vec![input(0,1,Action::Place{kind:"Geraldo".into(),at:spot})]}).unwrap(),vec![true]);
        let index=g.geraldo_items().iter().position(|i|i.name=="ShootyTurret").unwrap() as u16;
        let mut n=1;let near=g.towers[0].pos;
        for k in 0..400{
            n+=1;let at=[near[0]+(k%20) as f32*6.0-60.0,near[1]+(k/20) as f32*6.0-60.0];
            if r.apply(&mut g,&Frame{number:n,actions:vec![input(0,n,Action::Item{index,at:Some(at)})]}).unwrap()==vec![true]&&g.towers.len()==2{break;}
        }
        let t=g.towers.iter().position(|t|t.sub.is_some()).expect("no spot for the turret");let id=g.towers[t].id;
        let (last,other)=(TARGETS.iter().position(|m|*m==TargetMode::Last).unwrap() as u8,g.coop_wallets.as_ref().unwrap().balances[1]);
        assert_eq!(r.apply(&mut g,&Frame{number:n+1,actions:vec![input(1,1,Action::Target{tower:id,mode:last}),input(1,2,Action::Sell{tower:id}),input(0,n+1,Action::Target{tower:id,mode:last})]}).unwrap(),vec![false,false,true]);
        let t=g.towers.iter().position(|t|t.id==id).unwrap();assert_eq!(g.towers[t].target,TargetMode::Last);
        let (own,refund)=(g.coop_wallets.as_ref().unwrap().balances[0],g.sale_value(t));assert!(refund>0.0);
        assert_eq!(r.apply(&mut g,&Frame{number:n+2,actions:vec![input(0,n+2,Action::Sell{tower:id})]}).unwrap(),vec![true]);
        assert_eq!(g.coop_wallets.as_ref().unwrap().balances,[own+refund,other,0.0,0.0]);
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn purchases_and_refunds_cannot_spend_another_players_wallet(){
        let mut g=tests_support::game();g.cash=650.0;let mut r=Replica::new(vec![0,1]).unwrap();let p=spots();
        assert_eq!(r.apply(&mut g,&Frame{number:1,actions:vec![input(0,1,Action::Place{kind:"DartMonkey".into(),at:p[0]})]}).unwrap(),vec![true]);
        let id=g.towers[0].id;let own=g.coop_wallets.as_ref().unwrap().balances[0];assert!(own<325.0);
        assert_eq!(g.coop_wallets.as_ref().unwrap().balances[1],325.0);
        assert_eq!(r.apply(&mut g,&Frame{number:2,actions:vec![input(0,2,Action::Place{kind:"DartMonkey".into(),at:p[1]}),input(1,1,Action::Sell{tower:id})]}).unwrap(),vec![false,false]);
        let refund=g.sale_value(0);
        assert_eq!(r.apply(&mut g,&Frame{number:3,actions:vec![input(0,3,Action::Sell{tower:id})]}).unwrap(),vec![true]);
        assert_eq!(g.coop_wallets.as_ref().unwrap().balances,[own+refund,325.0,0.0,0.0]);
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn render_pacing_and_independently_drained_effects_do_not_change_simulation(){
        let mut a=tests_support::game();let mut b=tests_support::game();b.freeplay_seed=a.freeplay_seed;let mut ra=Replica::new(vec![0,1]).unwrap();let mut rb=Replica::new(vec![0,1]).unwrap();let p=spots();
        for number in 1..=300{
            let actions=match number{1=>vec![input(0,1,Action::Place{kind:"DartMonkey".into(),at:p[0]}),input(1,1,Action::Place{kind:"DartMonkey".into(),at:p[1]})],2=>vec![input(0,2,Action::StartRound)],_=>vec![]};
            let frame=Frame{number,actions};ra.apply(&mut a,&frame).unwrap();rb.begin(&mut b,&frame).unwrap();
            while rb.active(){rb.step(&mut b);b.sfx.clear();b.pops.clear();b.bursts.clear();}
            assert_eq!(ra.digest(&a),rb.digest(&b),"frame {number}");
        }
        assert!(a.popped>0);
    }
    #[test]
    #[ignore="local performance measurement"]
    fn coop_digest_benchmark(){
        let mut g=tests_support::game();g.debug_spawn("Red",2000,0.0);
        let replica=Replica::new(vec![0,1]).unwrap();let start=std::time::Instant::now();
        for _ in 0..100{std::hint::black_box(replica.digest(&g));}
        eprintln!("Co-op checksum: {} bloons, {:.3} ms average",g.bloons.len(),start.elapsed().as_secs_f64()*10.0);
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn pointers_are_independent_and_ability_sources_are_owned(){
        let mut g=tests_support::game();let def=g.tower_defs.iter().position(|(id,_)|id=="DartMonkey").unwrap();
        let a=tests_support::place_near(&mut g,def,180.0);let id_a=g.towers[a].id;
        let b=tests_support::place_near(&mut g,def,240.0);let id_b=g.towers[b].id;
        for _ in 0..4{assert!(g.upgrade(a,1));}
        for cd in g.towers[a].ability_cd.values_mut(){*cd=0.0;}
        let mut r=Replica::new(vec![0,1]).unwrap();r.owners.insert(id_a,0);r.owners.insert(id_b,1);
        let name=g.tier(a).unwrap().abilities[0].name.clone();assert!(r.ability(&g,1,&name).is_none());
        let action=r.ability(&g,0,&name).unwrap();g.start_round();
        assert_eq!(r.apply(&mut g,&Frame{number:1,actions:vec![input(0,1,Action::Pointer{at:[10.0,20.0]}),input(1,1,Action::Pointer{at:[-10.0,-20.0]}),input(1,2,action.clone())]}).unwrap(),vec![true,true,false]);
        assert_eq!(g.coop_pointer(id_a),Some([10.0,20.0]));assert_eq!(g.coop_pointer(id_b),Some([-10.0,-20.0]));
        assert_eq!(r.apply(&mut g,&Frame{number:2,actions:vec![input(0,2,action)]}).unwrap(),vec![true]);
        assert!(g.towers[a].ability_cd[&name]>0.0);
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn targeted_overclock_matches_single_player_and_accepts_an_ally_target(){
        fn setup()->(Game,usize,usize){
            let mut g=tests_support::game();let source=g.tower_defs.iter().position(|(n,_)|n=="EngineerMonkey").unwrap();
            let target=g.tower_defs.iter().position(|(n,_)|n=="DartMonkey").unwrap();
            let a=tests_support::place_near(&mut g,source,240.0);let b=tests_support::place_near(&mut g,target,350.0);
            for _ in 0..4{assert!(g.upgrade(a,1));}for cd in g.towers[a].ability_cd.values_mut(){*cd=0.0;}g.start_round();(g,a,b)
        }
        let (mut native,a,b)=setup();let (mut peer,_,_)=setup();peer.freeplay_seed=native.freeplay_seed;
        let name=native.tier(a).unwrap().abilities.iter().find(|a|a.overclock.is_some()).unwrap().name.clone();
        let mut replica=Replica::new(vec![0,1]).unwrap();replica.owners.insert(peer.towers[a].id,0);replica.owners.insert(peer.towers[b].id,1);
        replica.prepare(&mut native).unwrap();
        let mut action=replica.ability(&peer,0,&name).unwrap();if let Action::Ability{target,..}=&mut action{*target=Some(peer.towers[b].id);}
        assert!(native.activate_ability_on(&name,b));
        assert_eq!(replica.begin(&mut peer,&Frame{number:1,actions:vec![input(0,1,action)]}).unwrap(),vec![true]);
        assert_eq!(native.coop_digest(),peer.coop_digest());
        while replica.active(){native.step();replica.step(&mut peer);}
        assert_eq!(native.coop_digest(),peer.coop_digest());assert!(peer.towers[b].overclock.is_some());
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn targeted_darkshift_matches_single_player_and_bad_targets_do_not_spend_cooldown(){
        fn setup()->(Game,usize){let mut g=tests_support::game();let d=g.tower_defs.iter().position(|(n,_)|n=="SuperMonkey").unwrap();let t=tests_support::place_near(&mut g,d,260.0);for _ in 0..3{assert!(g.upgrade(t,2));}for cd in g.towers[t].ability_cd.values_mut(){*cd=0.0;}g.start_round();(g,t)}
        let (mut native,t)=setup();let (mut peer,_)=setup();peer.freeplay_seed=native.freeplay_seed;
        let name=native.tier(t).unwrap().abilities.iter().find(|a|a.darkshift.is_some()).unwrap().name.clone();
        let mut replica=Replica::new(vec![0,1]).unwrap();replica.owners.insert(peer.towers[t].id,0);
        replica.prepare(&mut native).unwrap();
        let from=native.towers[t].pos;let def=native.towers[t].def;
        let at=(0..32).map(|k|{let a=k as f32/32.0*std::f32::consts::TAU;[from[0]+36.0*a.cos(),from[1]+36.0*a.sin()]}).find(|&p|native.can_place(def,p)).unwrap();
        let mut action=replica.ability(&peer,0,&name).unwrap();if let Action::Ability{target,..}=&mut action{*target=Some(u64::MAX);}
        assert_eq!(replica.begin(&mut peer,&Frame{number:1,actions:vec![input(0,1,action)]}).unwrap(),vec![false]);assert_eq!(peer.towers[t].ability_cd[&name],0.0);
        while replica.active(){native.step();replica.step(&mut peer);}
        let mut action=replica.ability(&peer,0,&name).unwrap();if let Action::Ability{at:point,..}=&mut action{*point=Some(at);}
        assert!(native.activate_ability_at(&name,at));
        assert_eq!(replica.begin(&mut peer,&Frame{number:2,actions:vec![input(0,2,action)]}).unwrap(),vec![true]);
        assert_eq!(native.coop_digest(),peer.coop_digest());
        // (The move waits the Darkshift's delay.)
        for _ in 0..120{native.step();peer.step();}
        assert_eq!(native.coop_digest(),peer.coop_digest());assert_eq!(peer.towers[t].pos,at);
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn targeted_mega_mine_matches_single_player(){
        fn setup()->Game{
            let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../local_extracted");
            let mut data:crate::data::GameData=serde_json::from_slice(&std::fs::read(root.join("game/game.json")).unwrap()).unwrap();
            data.map=serde_json::from_slice(&std::fs::read(root.join("maps/logs/map.json")).unwrap()).unwrap();
            let pond=data.map.areas.iter().find(|a|a.kind==1).unwrap().points.clone();
            let at=[pond.iter().map(|p|p[0]).sum::<f32>()/pond.len() as f32,pond.iter().map(|p|p[1]).sum::<f32>()/pond.len() as f32];
            let mut g=Game::new(data);g.cash=1e9;let d=g.tower_defs.iter().position(|(n,_)|n=="AdmiralBrickell").unwrap();
            assert!(g.place(d,at));g.towers[0].tiers=[10,0,0];g.towers[0].ability_cd.clear();g.start_round();g
        }
        let mut native=setup();let mut peer=setup();peer.freeplay_seed=native.freeplay_seed;
        assert_eq!(native.coop_digest(),peer.coop_digest(),"initial mine state");
        let mut replica=Replica::new(vec![0,1]).unwrap();replica.owners.insert(peer.towers[0].id,0);
        replica.prepare(&mut native).unwrap();
        let at=native.track.pos(native.track.length()*0.3);
        let mut action=replica.ability(&peer,0,"Mega Mine").unwrap();if let Action::Ability{at:point,..}=&mut action{*point=Some(at);}
        assert!(native.activate_ability_at("Mega Mine",at));
        assert_eq!(replica.begin(&mut peer,&Frame{number:1,actions:vec![input(0,1,action)]}).unwrap(),vec![true]);
        assert_eq!(native.towers[0].ability_cd,peer.towers[0].ability_cd,"mine cooldowns");
        // (The mine is placed after the ability's 1 s delay.)
        for _ in 0..61{native.step();peer.step();}
        // (The Mega Mine at the chosen spot; the tower's own sea mines aren't this test's business.)
        let snapshot=|g:&Game|g.projectiles.iter().filter(|p|p.pos==at).map(|p|(p.uid,p.owner,p.pos,p.vel,p.frames_left,p.pierce,p.spec.damage,p.spec.radius)).collect::<Vec<_>>();
        assert_eq!(snapshot(&native),snapshot(&peer),"mine projectiles");
        assert!(!snapshot(&peer).is_empty());
    }

    // ---- Resync after a desync, with no game data ----

    /// Stand-in game data (nothing from the game): a Dart that shoots, Reds and Blues, a track.
    /// (Bloon radius 6: a radius under 5 files a bloon in no collision cell span, so nothing hits it.)
    fn stand_in()->Game{
        let p=|pierce:u32|serde_json::json!({"pierce":pierce,"radius":3,"damage":1,"immune":0,"speed":400,"lifespan":1.0});
        let tier=|pierce:u32|serde_json::json!({"range":34,"attacks":[{"range":34,"camo":false,"weapons":[{"rate":0.35,"emission":{"kind":"Single"},"projectile":p(pierce),"crit":null}]}]});
        let d=serde_json::json!({"start":{"cash":5000,"lives":200},"bloon_mutator_data":{},
            "bloons":{"Red":{"speed":40,"maxHealth":1,"radius":6,"leakDamage":1,"children":[],"sprite":null},
                      "Blue":{"speed":50,"maxHealth":1,"radius":6,"leakDamage":2,"children":["Red"],"sprite":null}},
            "towers":{"Dart":{"cost":200,"range":34,"radius":6,"icon":""}},
            "tower_tiers":{"Dart":{"tiers":{"000":tier(1),"100":tier(2)},"upgrades":[{"name":"Sharp","cost":100,"path":0,"tier":0}]}},
            "shop":[{"id":"Dart","cost":200,"set":1,"hero":false,"icon":null}],
            "rounds":[[{"bloon":"Red","count":30,"start":0,"duration":6}],[{"bloon":"Blue","count":30,"start":0,"duration":6}]],
            "map":{"areas":[],"path":[[-158,-20],[-60,-20],[-60,60],[40,60],[40,-50],[158,-50]]}});
        let mut d:crate::data::GameData=serde_json::from_value(d).unwrap();d.mode=String::new();
        let mut g=Game::new(d);g.freeplay_seed=7;g
    }
    /// Spots by the track where a Dart fits.
    fn stand_in_spots(g:&Game)->Vec<[f32;2]>{
        let mut out:Vec<[f32;2]>=Vec::new();let len=g.track.length();
        for k in 0..24{
            let c=g.track.pos(len*(k as f32+0.5)/24.0);
            // (Diagonal: off the straight track's centre line. The stand-in map has no track area.)
            for (dx,dy) in [(18.0f32,18.0f32),(-18.0,-18.0),(18.0,-18.0),(-18.0,18.0)]{
                let q=[c[0]+dx,c[1]+dy];
                if g.can_place(0,q)&&out.iter().all(|o|(o[0]-q[0]).hypot(o[1]-q[1])>=16.0){out.push(q);}
            }
        }
        out
    }
    /// A state made up by a changed host can be whole and still name a tower that doesn't exist: playing on
    /// from it closed the guest's game.
    #[test]fn a_made_up_state_stops_the_match_and_not_the_game(){
        let (mut host,mut r)=(stand_in(),Replica::new(vec![0,1]).unwrap());
        r.prepare(&mut host).unwrap();r.start=Some(Box::new(host.clone()));
        let mut guest=host.clone();let mut runtime=Runtime::new(vec![0,1],&mut guest).unwrap();runtime.replica.start=r.start.clone();
        let at=stand_in_spots(&host)[0];
        r.apply(&mut host,&Frame{number:1,actions:vec![input(0,1,Action::Place{kind:"Dart".into(),at}),input(0,2,Action::StartRound)]}).unwrap();
        host.towers[0].def=9999;
        let sent=crate::saved_state::save(&host,&r,&crate::saved_state::known(&r).unwrap()).unwrap();
        let e=runtime.caught(&mut guest,|run,g|{
            assert!(run.states.load(g,&mut run.replica,1,&sent)&&g.towers.len()==1);
            for number in 2..=60{run.replica.apply(g,&Frame{number,actions:Vec::new()})?;}Ok(())
        }).unwrap_err();
        assert!(e.contains("left the match"),"{e}");
        assert!(guest.towers.is_empty(),"the broken game isn't the one drawn behind the message");
        // Nothing else changes: an update that ends well, or with its own message, does as before.
        assert_eq!(runtime.caught(&mut guest,|_,g|{g.cash=77.0;Ok(())}),Ok(()));
        assert_eq!(runtime.caught(&mut guest,|_,_|Err("why".into())),Err("why".into()));assert_eq!(guest.cash,77.0);
    }
    /// Two clients of a match on the stand-in data: the guest's game is knocked out of sync at
    /// frame 40 (as a bug or a cosmic ray would). The digests show it at that frame; the guest
    /// resyncs (Replica::resync: the game as the match began, every frame so far played again, as
    /// the frames a resync hands over) and agrees with the host on every later frame.
    #[test]fn a_desynced_client_rebuilds_from_the_match_frames_and_agrees_again(){
        let (mut ga,mut gb)=(stand_in(),stand_in());
        let (mut ra,mut rb)=(Replica::new(vec![0,1]).unwrap(),Replica::new(vec![0,1]).unwrap());
        ra.prepare(&mut ga).unwrap();rb.prepare(&mut gb).unwrap();
        ra.start=Some(Box::new(ga.clone()));rb.start=Some(Box::new(gb.clone()));
        let spots=stand_in_spots(&ga);assert!(spots.len()>=4,"room for darts");
        let mut seq=[0u64;2];
        let mut history:Vec<Frame>=Vec::new();
        let mut found=None;
        for number in 1..=600u64{
            let mut actions=Vec::new();
            let mut push=|slot:u8,action:Action|{seq[slot as usize]+=1;actions.push(input(slot,seq[slot as usize],action));};
            match number{
                1=>{push(0,Action::Place{kind:"Dart".into(),at:spots[0]});push(1,Action::Place{kind:"Dart".into(),at:spots[spots.len()/2]});},
                2=>push(0,Action::StartRound),
                n if n%150==0=>push(1,Action::StartRound),
                _=>{},
            }
            let frame=Frame{number,actions};
            // (Through the wire format, as a guest gets it.)
            let wire:Frame=serde_json::from_slice(&serde_json::to_vec(&frame).unwrap()).unwrap();
            ra.apply(&mut ga,&frame).unwrap();rb.apply(&mut gb,&wire).unwrap();history.push(wire);
            if number==40{gb.lives-=1.0;}
            let (da,db)=(ra.digest(&ga),rb.digest(&gb));
            if da!=db{
                assert!(found.is_none(),"agrees again after the resync (frame {number})");
                found=Some(number);
                rb.resync(&mut gb).unwrap();
                assert_eq!(rb.frame,0);assert!(rb.restarted,"the main loop drops what it held of the old game");
                for f in &history{rb.apply(&mut gb,f).unwrap();}
                assert_eq!(rb.digest(&gb),ra.digest(&ga),"rebuilt to the host's state at frame {number}");
            }
        }
        assert_eq!(found,Some(40),"the desync is seen at the frame it happened");
        assert!(ga.popped>0,"a real match was played: darts popped bloons");
        assert!(rb.owns(1,gb.towers.iter().find(|t|t.sub.is_none()&&t.pos==spots[spots.len()/2]).unwrap().id),"ownership rebuilt too");
    }

    /// Any input another player's game can send: whatever is valid on the wire, with numbers from nowhere.
    fn any_action(next:&mut impl FnMut()->u64)->Action{
        let n=next();
        let id=|n:u64|if n%5==0{n}else{n%8};
        let at=|n:u64|{let v=|k:u64|match k%7{0=>4096.0,1=>-4096.0,2=>0.0,3=>1e-30,_=>(k%320) as f32-160.0};[v(n),v(n>>20)]};
        let (tower,spot,index)=(id(next()),at(next()),(next()%300) as u16);
        let change=|n:u64|match n%20{0=>TowerChange::CamoPriority(true),13=>TowerChange::MarkedPriority(true),1=>TowerChange::Submerged(true),2=>TowerChange::Reverse,3=>TowerChange::Hand{left:true},4=>TowerChange::LeftTarget((n>>8) as u8%32),
            5=>TowerChange::DefaultPoint,6=>TowerChange::Stance,7=>TowerChange::CollectBank,8=>TowerChange::BankDeposit,9=>TowerChange::MovePet{slot:(n>>8) as u8%2,at:at(n>>9)},
            10=>TowerChange::Merge{slot:(n>>8) as u8%8,into:id(n>>9)},11=>TowerChange::RegrowLink{farm:id(n>>9)},12=>TowerChange::TechManual(true),14=>TowerChange::Pursuit((n>>9)%2==0),15=>TowerChange::Jump{at:at(n>>9)},16=>TowerChange::ToggleAbility,17=>TowerChange::Recharge,18=>TowerChange::Patrol{from:at(n>>9),to:at(n>>13)},_=>TowerChange::SwapWeapon(true)};
        let word=|n:u64|["Dart","Nothing","","DartMonkey1","mod:script"][n as usize%5].to_owned();
        match n%36{
            0..=5=>Action::Place{kind:"Dart".into(),at:at(next())},6=>Action::Place{kind:word(next()),at:spot},7|8=>Action::Upgrade{tower,path:(n>>9) as u8%3},9=>Action::Sell{tower},
            10=>Action::Target{tower,mode:(n>>9) as u8%32},11=>Action::Point{tower,at:spot},12=>Action::Ability{tower,index:index%256,any:n&1==1,at:Some(spot),target:None},13=>Action::Ability{tower,index:index%256,any:false,at:None,target:Some(id(next()))},
            14|15=>Action::StartRound,16=>Action::Pointer{at:spot},17=>Action::Collect{at:spot},18=>Action::Speed{value:3},19=>Action::AutoStart{value:n&64==0},20=>Action::Freeplay,21=>Action::Special{tower},
            22=>Action::Donate{to:(n>>9) as u8%4,amount:[1.0,1e-300,f64::MAX,50.5][(n>>12) as usize%4]},23=>Action::RequestCash,24|25=>Action::Tower{tower,change:change(next())},26=>Action::CollectBanks,
            27=>Action::Removeable{index},28=>Action::Paragon{tower,extra:[0.0,999_999_999.0,1e-300][(n>>9) as usize%3]},29=>Action::Item{index:index%256,at:Some(spot)},30=>Action::Power{id:word(next()),at:spot},
            31=>Action::ModEvent{owner:word(next()),event:word(next())},32=>Action::MapClick{index},33=>Action::Gizmo{index},34=>Action::ThemeUpgrade{tower},
            _=>match (n>>9)%8{0=>Action::Spell{tower,spell:(n>>12) as u8%16},1=>Action::AbilityLine{tower,index:index%256,from:spot,to:at(next())},2=>Action::Insta{kind:"Dart".into(),tiers:[(n>>12) as u8,(n>>20) as u8,(n>>28) as u8],at:spot},
                3=>Action::FreeplayWithout{slot:(n>>12) as u8%4},4=>Action::Emote{id:"Wave".into()},5=>Action::MonkeyName{key:"DartMonkey1".into(),name:"x".into()},6=>Action::Continue,_=>Action::Restart},
        }
    }
    /// Thousands of inputs of every kind, most of them nonsense, from both players: each is applied or
    /// refused, the same on both games, and nothing panics.
    #[test]fn any_input_a_player_can_send_is_applied_or_refused_alike(){
        for seed in 1..=4u64{
            let mut x=seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);let mut next=move||{x^=x<<13;x^=x>>7;x^=x<<17;x>>8};
            let (mut ga,mut gb)=(stand_in(),stand_in());
            let (mut ra,mut rb)=(Replica::new(vec![0,1]).unwrap(),Replica::new(vec![0,1]).unwrap());
            ra.prepare(&mut ga).unwrap();rb.prepare(&mut gb).unwrap();
            ra.start=Some(Box::new(ga.clone()));rb.start=Some(Box::new(gb.clone()));
            let mut seq=[0u64;2];
            for number in 1..=150u64{
                let actions=(0..next()%6).filter_map(|_|{
                    let action=any_action(&mut next);if !action.valid(){return None;}
                    let slot=(next()%2) as u8;seq[slot as usize]+=1;Some(input(slot,seq[slot as usize],action))
                }).collect();
                let frame=Frame{number,actions};
                let wire:Frame=serde_json::from_slice(&serde_json::to_vec(&frame).unwrap()).unwrap();
                assert_eq!(ra.apply(&mut ga,&frame).unwrap(),rb.apply(&mut gb,&wire).unwrap(),"seed {seed}, frame {number}: {frame:?}");
                assert_eq!(ra.digest(&ga),rb.digest(&gb),"seed {seed}, frame {number}: {frame:?}");
            }
        }
    }
    /// The host's state with bytes changed or cut off on the way is refused and the game stays as it was. One made
    /// up with a right checksum is read to the end or refused, without a panic or memory without end.
    #[test]fn a_damaged_state_from_the_host_is_refused(){
        let (mut g,mut r)=(stand_in(),Replica::new(vec![0,1]).unwrap());
        r.prepare(&mut g).unwrap();r.start=Some(Box::new(g.clone()));
        let spots=stand_in_spots(&g);
        r.apply(&mut g,&Frame{number:1,actions:vec![input(0,1,Action::Place{kind:"Dart".into(),at:spots[0]}),input(1,1,Action::Place{kind:"Dart".into(),at:spots[2]}),input(0,2,Action::StartRound)]}).unwrap();
        let start=r.start.clone().unwrap();
        for number in 2..=30{r.apply(&mut g,&Frame{number,actions:Vec::new()}).unwrap();}
        let known=crate::saved_state::known(&r).unwrap();
        let plain=crate::saved_state::bytes(&g,&r,&known).unwrap();
        let mut x=0x9e37_79b9_7f4a_7c15u64;let mut next=move||{x^=x<<13;x^=x>>7;x^=x<<17;(x>>8) as usize};
        let good=crate::saved_state::pack(&plain,&known.hash).unwrap();
        let mut load=|packed:&[u8]|{
            let (mut gg,mut rr)=((*start).clone(),Replica::new(vec![0,1]).unwrap());
            rr.prepare(&mut gg).unwrap();rr.start=Some(start.clone());
            let before=rr.digest(&gg);
            let loaded=States::default().load(&mut gg,&mut rr,30,packed);
            assert!(loaded||rr.digest(&gg)==before);loaded.then(||rr.digest(&gg))
        };
        let whole=load(&good);assert!(whole.is_some(),"the whole one loads");
        for n in 0..300{
            let mut spoil=|bytes:&mut Vec<u8>|{
                for _ in 0..1+next()%4{let i=next()%bytes.len();let old=bytes[i];while bytes[i]==old{bytes[i]=match next()%4{0=>0,1=>0xff,2=>old^(1<<(next()%8)),_=>next() as u8};}}
                if n%10==9{bytes.truncate(next()%bytes.len());}
            };
            let mut sent=good.clone();spoil(&mut sent);
            // (A changed byte may still unpack to the same state.)
            let got=load(&sent);assert!(got.is_none()||got==whole);
            let mut made_up=plain.clone();spoil(&mut made_up);
            load(&crate::saved_state::pack(&made_up,&known.hash).unwrap());
        }
    }
    #[test]fn pending_places_reserve_cash_free_footprint_and_surface_rejections(){
        let mut g=stand_in();
        // Two players share 500 -> 250 each; give player 0 one free Dart.
        g.cash=500.0;
        g.free_towers.push(("Dart".into(),1));
        let mut rt=Runtime::new(vec![0,1],&mut g).unwrap();
        g.coop_project_cash(0);
        let spots=stand_in_spots(&g);assert!(spots.len()>=3);
        assert!(rt.place_ok(&g,0,spots[0],None));
        // First queued Dart uses the free charge (cost 0) and blocks its footprint + free count.
        rt.queue_place(&g,1,0,spots[0],None);
        assert_eq!(rt.pending_cash(),0.0);
        assert_eq!(rt.pending_free("Dart"),1);
        assert!(!rt.place_ok(&g,0,spots[0],None),"same spot overlaps pending ghost");
        assert!(rt.place_ok(&g,0,spots[1],None),"250 cash covers a second non-free 200 Dart");
        // Second queued Dart consumes 200 of the 250 cash, leaving 50 (< 200 for a third).
        rt.queue_place(&g,2,0,spots[1],None);
        assert_eq!(rt.pending_cash(),200.0);
        assert!(!rt.place_ok(&g,0,spots[2],None),"not enough cash left for a third 200 Dart");
        // Frame 1 executes slot 0's seq 1 & 2, plus a doomed seq 3 placed on top of spots[0].
        let frame=Frame{number:1,actions:vec![
            input(0,1,Action::Place{kind:"Dart".into(),at:spots[0]}),
            input(0,2,Action::Place{kind:"Dart".into(),at:spots[1]}),
            input(0,3,Action::Place{kind:"Dart".into(),at:spots[0]}),
        ]};
        rt.begin_frame(&mut g,&frame,0).unwrap();
        assert!(rt.pending_places.is_empty(),"settled sequences drained");
        assert_eq!(rt.rejected_places,vec![("Dart".into(),spots[0])],"rejected placement surfaced once");
    }

    #[test]fn donate_and_cash_request_record_events_once_and_clear_on_resync(){
        let mut g=stand_in();
        g.cash=1000.0;
        let mut rt=Runtime::new(vec![0,1],&mut g).unwrap();
        rt.replica.start=Some(Box::new(g.clone()));
        let frame=Frame{number:1,actions:vec![
            input(0,1,Action::RequestCash),
            input(1,1,Action::Donate{to:0,amount:100.0}),
        ]};
        rt.begin_frame(&mut g,&frame,0).unwrap();
        assert_eq!(rt.replica.cash_requests,vec![0]);
        assert_eq!(rt.replica.donations.len(),1);
        assert_eq!(rt.replica.donations[0].0,1);
        assert_eq!(rt.replica.donations[0].1,0);
        assert!(rt.replica.donations[0].2>0.0);
        rt.replica.resync(&mut g).unwrap();
        assert!(rt.replica.cash_requests.is_empty());
        assert!(rt.replica.donations.is_empty());
    }
}

/// The upgrade last sent to the room. A press reaches the game some frames later, so a second quick press on the
/// same path would buy the next tier too, at a price the panel never showed: it is dropped until the tiers have
/// changed (or a second has passed, the first one having been refused).
#[derive(Default)]
pub(crate) struct SentUpgrade(Option<(u64, u8, [u8; 3], f64)>);

impl SentUpgrade {
    pub(crate) fn fresh(&mut self, tower: u64, path: u8, tiers: [u8; 3], now: f64) -> bool {
        if self.0.is_some_and(|(t, p, k, at)| (t, p, k) == (tower, path, tiers) && now - at < 1.0) {
            return false;
        }
        self.0 = Some((tower, path, tiers, now));
        true
    }
}

#[cfg(test)]
#[test]
fn a_second_quick_upgrade_press_is_not_sent_before_the_first_has_landed() {
    let mut s = SentUpgrade::default();
    assert!(s.fresh(1, 0, [4, 0, 0], 10.0));
    assert!(!s.fresh(1, 0, [4, 0, 0], 10.1));
    assert!(s.fresh(1, 1, [4, 0, 0], 10.1));
    assert!(s.fresh(1, 0, [5, 0, 0], 10.2));
    assert!(s.fresh(1, 0, [5, 0, 0], 11.5));
}
