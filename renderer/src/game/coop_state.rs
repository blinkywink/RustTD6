//! Canonical diagnostic state for replay checks. Excludes visual/audio queues.
//! It covers primary combat state and clocks, not every nested mutator yet.
use super::*;
/// The digest's hasher; with `trace` it also keeps every value fed, under the name it was fed by
/// (`coop_digest_trace`: a co-op desync's first differing field).
pub(crate) struct Sink{h:blake3::Hasher,trace:Option<Vec<(&'static str,Vec<u8>)>>,label:&'static str}
impl Sink{
    fn update(&mut self,bytes:&[u8]){self.h.update(bytes);if let Some(t)=&mut self.trace{t.push((self.label,bytes.to_vec()));}}
}
trait Feed{fn feed(&self,h:&mut Sink);}
macro_rules! ints{($($t:ty),*)=>{$(impl Feed for $t{fn feed(&self,h:&mut Sink){h.update(&self.to_le_bytes());}})*};}
ints!(u64,u32,u8,i32,i64);
impl Feed for usize{fn feed(&self,h:&mut Sink){(*self as u64).feed(h);}}
impl Feed for f32{fn feed(&self,h:&mut Sink){self.to_bits().feed(h);}}
impl Feed for f64{fn feed(&self,h:&mut Sink){self.to_bits().feed(h);}}
impl Feed for bool{fn feed(&self,h:&mut Sink){(*self as u8).feed(h);}}
impl Feed for str{fn feed(&self,h:&mut Sink){self.len().feed(h);h.update(self.as_bytes());}}
impl Feed for String{fn feed(&self,h:&mut Sink){self.as_str().feed(h);}}
impl<T:Feed+?Sized> Feed for &T{fn feed(&self,h:&mut Sink){T::feed(*self,h);}}
impl<T:Feed> Feed for Option<T>{fn feed(&self,h:&mut Sink){self.is_some().feed(h);if let Some(v)=self{v.feed(h);}}}
impl<T:Feed> Feed for Vec<T>{fn feed(&self,h:&mut Sink){self.len().feed(h);for v in self{v.feed(h);}}}
impl<T:Feed,const N:usize> Feed for [T;N]{fn feed(&self,h:&mut Sink){for v in self{v.feed(h);}}}
impl<A:Feed,B:Feed> Feed for (A,B){fn feed(&self,h:&mut Sink){self.0.feed(h);self.1.feed(h);}}
impl<A:Feed,B:Feed,C:Feed> Feed for (A,B,C){fn feed(&self,h:&mut Sink){self.0.feed(h);self.1.feed(h);self.2.feed(h);}}
impl<A:Feed,B:Feed,C:Feed,D:Feed> Feed for (A,B,C,D){fn feed(&self,h:&mut Sink){self.0.feed(h);self.1.feed(h);self.2.feed(h);self.3.feed(h);}}
impl<K:Feed,V:Feed> Feed for std::collections::BTreeMap<K,V>{fn feed(&self,h:&mut Sink){self.len().feed(h);for (key,value) in self{key.feed(h);value.feed(h);}}}
macro_rules! feed{($h:expr,$($value:expr),+)=>{$($h.label=stringify!($value);$value.feed($h);)+};}
impl Game{
    /// A player's ability `index` of their tower `t`, by single player's own functions and with the input it takes: that tower's
    /// (its panel's button, own_ability*) or, with `any` (the ability bar), the first of the player's towers with an ability of
    /// that name that can use it now (player_ability*). The acting player is set.
    pub(crate) fn coop_ability(&mut self,t:usize,index:usize,any:bool,point:Option<[f32;2]>,target:Option<usize>)->bool{
        let Some(ability)=self.tier(t).and_then(|tier|tier.abilities.get(index)).cloned()else{return false;};
        let name=ability.name.clone();
        let from=(!any).then_some(t);
        // (Carpet Bomb takes a line: coop_ability_line.)
        if target.is_some_and(|o|o>=self.towers.len())||ability.carpet.is_some(){return false;}
        match (Self::is_redeploy(&ability),self.ability_targets_tower(&name),self.ability_targets_point(&name),point,target){
            (true,_,_,Some(p),Some(other))=>!self.mod_before_ability(from,&name,point,target)&&self.redeploy_from(from,&name,other,p),
            (false,true,_,None,Some(other))=>match from{Some(t)=>self.own_ability_on(t,&name,other),None=>self.player_ability_on(&name,other)},
            (false,false,true,Some(p),None)=>match from{Some(t)=>self.own_ability_at(t,&name,p),None=>self.player_ability_at(&name,p)},
            (false,false,false,None,None)=>match from{Some(t)=>self.own_ability(t,&name),None=>self.player_ability(&name)},
            _=>false,
        }
    }
    /// A player's Carpet Bomb along `from` -> `to`: the first of their towers that can (player_ability_line).
    pub(crate) fn coop_ability_line(&mut self,t:usize,index:usize,from:[f32;2],to:[f32;2])->bool{
        let Some(name)=self.tier(t).and_then(|tier|tier.abilities.get(index)).map(|a|a.name.clone())else{return false;};
        self.player_ability_line(&name,from,to)
    }
    /// Co-op: the hero this player places, into the shop's hero slot (what the HUD offers). A co-op
    /// match's game data is built without the player's own hero (`game_data_with(.., None, ..)`):
    /// Game::new orders the tower definitions by shop position, so with each player's hero in the
    /// slot a hero's definition index differed between players and the first hero placed put the
    /// match out of sync (co-op soak, 2026-12-21). Only the shop changes here, not the definitions.
    pub(crate) fn coop_local_hero(&mut self,hero:&str){
        let Some(item)=self.heroes.iter().find(|h|h.id==hero).cloned()else{return};
        if self.challenge.as_ref().is_some_and(|c|!challenge::challenge_shop_allows(c,hero,true)){return;}
        if let Some(slot)=self.shop.iter().position(|s|s.hero){self.shop[slot]=item;}
    }
    pub(crate) fn coop_pointer(&self,id:u64)->Option<[f32;2]>{
        if self.coop_pointers.is_empty(){return self.pointer;}
        if let Some(point)=self.coop_pointers.get(&id){return *point;}
        self.towers.iter().find(|t|t.id==id).and_then(|t|t.sub.as_ref()).and_then(|s|self.coop_pointers.get(&s.parent).copied().flatten())
    }
    pub(crate) fn coop_digest(&self)->[u8;32]{
        let mut sink=Sink{h:blake3::Hasher::new(),trace:None,label:""};self.coop_digest_into(&mut sink);*sink.h.finalize().as_bytes()
    }
    /// What `coop_digest` hashes, value by value with its name (a soak replay's dump, tools/coop_soak).
    pub(crate) fn coop_digest_trace(&self)->Vec<(&'static str,Vec<u8>)>{
        let mut sink=Sink{h:blake3::Hasher::new(),trace:Some(Vec::new()),label:""};self.coop_digest_into(&mut sink);sink.trace.unwrap_or_default()
    }
    fn coop_digest_into(&self,h:&mut Sink){
        let (cash,debt,rate)=self.coop_wallets.as_ref().map_or((self.cash,self.debt,self.loans.first().map_or(0.0,|l|l.rate as f64)),|w|(w.total(),w.debt(),0.0));
        self.coop_wallets.is_some().feed(h);if let Some(w)=&self.coop_wallets{for l in &w.loans{feed!(h,l.slot,l.tower,l.left,l.rate);}feed!(h,w.players,w.balances,w.debts,w.actor,w.owners,self.match_players);}
        feed!(h,self.mode_name,cash,debt,rate,self.lives,self.round,self.round_active,self.round_frame,self.steps,
            self.rng,self.freeplay_seed,self.next_id,self.next_uid,self.pending,self.sandbox_queue.iter().map(|q|(q.0,q.1)).collect::<Vec<_>>(),self.popped,self.game_over,self.won,self.freeplay,
            self.routs,self.danger,self.leaked,self.syphon,self.typed_made,self.bounds);
        feed!(h,self.tech_links,self.totem_rounds,self.power_expiries,self.shield_mods,self.shield_gain,self.interval_last,self.camo_farms,self.banker_loans,self.doomed_towers,self.knock_kills);
        // (A mod's `before_fire` skips, `end_match` and `spawn` onto a track: only then, so other
        // games hash as before.)
        if !self.mod_skips.is_empty(){self.mod_skips.len().feed(h);for (t,l) in &self.mod_skips{feed!(h,t,l);}}
        if let Some(m)=self.match_result{m.feed(h);}
        if self.sandbox_queue.iter().any(|q|q.2!=ROTATE){self.sandbox_queue.iter().map(|q|q.2).collect::<Vec<u8>>().feed(h);}
        self.tracks.len().feed(h);for track in &self.tracks{feed!(h,track.pts,track.cum);}
        self.towers.len().feed(h);
        for t in &self.towers{
            feed!(h,t.id,t.def,t.pos,t.tiers,t.invested,t.target.label(),t.point,t.weapons.iter().map(|w|(w.last as u64,w.anim as u64,w.missed,w.round_shots)).collect::<Vec<_>>(),t.shots,t.bank,t.pops,t.xp,t.auto_t,t.focus,t.weapon_b,t.ability_swap,t.mute,t.ultra,t.overclock,t.range_up,t.rage,t.angle);
            feed!(h,t.peel_credit,t.regrow_link,t.regrow_count,t.tech_manual,t.tech_bots,t.tech_spawn,t.tech_select,t.tech_zone,t.tech_go_last,t.tech_x2_last,t.tech_x2_at,t.area_on,t.hover_target,t.hover_carry,t.hover_deploy,t.redeploying);
            let mut abilities:Vec<_>=t.ability_cd.iter().collect();abilities.sort_unstable_by_key(|(key,_)|*key);abilities.feed(h);
            if !t.ability_charges.is_empty(){let mut charges:Vec<_>=t.ability_charges.iter().collect();charges.sort_unstable();charges.feed(h);}
            t.air.is_some().feed(h);if let Some(a)=&t.air{feed!(h,a.pos,a.vel,a.angle,a.phase,a.height,a.dive,a.grab,a.wait,a.tick,a.on_path,a.bank,a.pitch,a.scale,a.tt,a.age,a.rm_pursuit,a.rm_jump,a.rm_jump_dest);}
        }
        self.bloons.len().feed(h);
        for b in &self.bloons{
            feed!(h,b.id,b.kind,b.dist,b.pos,b.hp,b.path,b.base,b.decamo,b.grow_t,b.grow_ceiling,b.effects.len());
            for e in &b.effects{
                feed!(h,e.id,e.frames_left,e.layers,e.owner);
                match &e.kind{
                    EffectKind::Slow{mult,glue,bonus,..}=>{feed!(h,0u8,mult,glue,bonus);},EffectKind::Freeze{immune,speed}=>{feed!(h,1u8,immune,speed);},
                    EffectKind::Dot{damage,interval,tick,immune,..}=>{feed!(h,2u8,damage,interval,tick,immune);},
                    EffectKind::Brittle{damage}=>{feed!(h,3u8,damage);},
                    EffectKind::Emit{interval,tick,..}=>{feed!(h,4u8,interval,tick);},EffectKind::PopEmit{..}=>5u8.feed(h),EffectKind::DestroyEmit{..}=>13u8.feed(h),
                    EffectKind::Mark{damage_mult,cash_mult,ign}=>{feed!(h,6u8,damage_mult,cash_mult,ign);},EffectKind::Strip=>7u8.feed(h),
                    EffectKind::Worth{per_tier,cash}=>{feed!(h,8u8,per_tier,cash);},
                    EffectKind::Trance(t)=>{let (tw,rot,el,o,en,sq,ea)=(&t.tower,&t.rotation,&t.elapsed,&t.orig,&t.entered,&t.in_seq,&(t.ended_at as i32));feed!(h,9u8,tw,rot,el,o,en,sq,ea);},EffectKind::Cooldown=>10u8.feed(h),
                    EffectKind::Unarmor{bits}=>{feed!(h,11u8,bits);},
                    EffectKind::Knock{m}=>{feed!(h,12u8,m[0].to_bits());feed!(h,m[1].to_bits());feed!(h,m[2].to_bits());},
                    EffectKind::Carry{uids,..}=>{feed!(h,14u8,uids);},
                    EffectKind::PopFx{..}=>15u8.feed(h),EffectKind::OutOfBounds{dir,speed}=>{feed!(h,17u8,dir[0].to_bits(),dir[1].to_bits(),speed);},
                    EffectKind::Tag{tag}=>{40u8.feed(h);tag.as_ref().feed(h);},
                    EffectKind::MoveToBoss{mult,min,max}=>{feed!(h,41u8,mult,min,max);},
                    EffectKind::Gold{flat,mult,..}=>{feed!(h,16u8,flat,mult);},
                }
            }
        }
        self.projectiles.len().feed(h);
        for p in &self.projectiles{
            feed!(h,p.uid,p.owner,p.pos,p.vel,p.frames_left,p.pierce,p.target,p.origin,p.wait,p.bounces,p.bounces_more,p.camo,p.fwd,p.path_d,p.on_track,p.clear_t,p.seek,p.moving,p.rounds_left,p.value,p.refresh_t,p.interval_t,
                p.cash_base,p.spec.damage,p.spec.pierce,p.spec.radius,p.spec.immune,p.spec.speed,p.spec.lifespan,p.spec.pierce_cost);
            if p.hit.big.is_empty(){p.hit.small.feed(h);}else{let mut ids:Vec<_>=p.hit.big.iter().copied().collect();ids.sort_unstable();ids.feed(h);}
        }
        // Only with a Corvus, so checksums without one are unchanged.
        for (id,c) in &self.corvus{
            feed!(h,id,c.mana,c.will,c.attune,c.balance,c.haunt_mana,c.recovering,c.recovery_frames,c.barrier_absorbed,c.barrier_max,c.absorb,c.absorb_at,c.duplicate,c.echo_due,c.cancel_at,c.grown);
            c.shots.len().feed(h);for s in &c.shots{feed!(h,s.0,s.1,s.2);}
            for d in [&c.continuous,&c.instant,&c.cooldown]{d.entries().iter().map(|(id,t)|(*id,t.frames,t.total)).collect::<Vec<_>>().feed(h);}
        }
        // Only with a boss, so checksums without one are unchanged.
        if let Some(b)=&self.boss_game{
            if b.wave{b.next.feed(h);}
            feed!(h,b.family,b.elite,b.spawn_rounds,b.current,b.spawn_times,b.timers,b.waits,b.invulnerable,b.round_ending,b.death_end,b.immunity,b.rock_spawn,b.emit_imm,b.emit_seq,b.armour.len(),b.flights.len());
            let mut anims:Vec<_>=b.anim_index.iter().map(|(k,v)|(*k,*v)).collect();anims.sort_unstable();
            let mut immune:Vec<_>=b.set_immune.iter().map(|(k,v)|(*k,*v)).collect();immune.sort_unstable();
            feed!(h,anims,immune,b.heat.level,b.heat.active,b.heat.cooldown,b.heat.last,b.pierce_add);
            b.reflect.len().feed(h);for r in &b.reflect{feed!(h,r.0,r.1);}
            if b.diamond.on{
                let d=&b.diamond;feed!(h,"diamondback",d.all.iter().map(|&s|d.segs[s].id).collect::<Vec<_>>(),d.middles.len(),d.broken_at,d.until,d.damage_mult,d.invulnerable,d.shield);
                for s in &d.segs{feed!(h,s.id,s.death_end,s.gone,s.counted,s.max_count);}
                for l in &b.armour{l.hp.feed(h);}
            }
            b.tombs.len().feed(h);for t in &b.tombs{feed!(h,t.id,t.enabled,t.tier,t.last,t.spawns,t.speed_mod,t.destroy_at,t.timers);}
        }
        // Only while a Paragon's own ability runs, so checksums without one are unchanged.
        for t in &self.towers{if t.pab.running(){t.id.feed(h);t.pab.digest(|v|v.feed(h));}}
        // Appended only with mods, so checksums without them are unchanged.
        if self.mod_runtime.loaded()||self.bloons.iter().any(|b|b.mod_hold.is_some()||b.mod_tags.is_some()||b.mod_data.is_some())
            ||self.towers.iter().any(|t|t.mod_data.is_some())||self.projectiles.iter().any(|p|p.mod_data.is_some()){
            "mods".feed(h);
            for b in &self.bloons{
                b.mod_hold.feed(h);
                let tags=b.mod_tags.as_deref().map_or(&[][..],|v|v);
                tags.len().feed(h);for (tag,expires,inherit) in tags{feed!(h,tag,expires,inherit);}
                crate::mod_refs::hash_slots(&b.mod_data,&mut h.h);
            }
            for t in &self.towers{crate::mod_refs::hash_slots(&t.mod_data,&mut h.h);}
            for p in &self.projectiles{crate::mod_refs::hash_slots(&p.mod_data,&mut h.h);}
            self.mod_runtime.hash_state(&mut h.h);
            // (Stage C's events and sources, and the leak state `before_leak` can change: only
            // with an api 2 script.)
            if self.mod_runtime.has_v2(){
                self.mod_events.hash(&mut h.h);
                self.projectiles.ends.len().feed(h);for &(u,r) in &self.projectiles.ends{feed!(h,u,r);}
                feed!(h,self.shield.to_bits(),self.took_leak_damage);
                // (`mod_spawn`'s caps.)
                self.mod_runtime.spawn_live.len().feed(h);for &u in &self.mod_runtime.spawn_live{u.feed(h);}
                feed!(h,self.mod_runtime.spawn_step.0,self.mod_runtime.spawn_step.1);
                // (The players' mod-camera looks: input, once one has come.)
                if let Some(looks)=&self.mod_runtime.looks{"looks".feed(h);for l in looks{feed!(h,l[0].to_bits(),l[1].to_bits());}}
                for p in &self.projectiles{p.mod_src.feed(h);}
                for b in &self.bloons{b.effects.len().feed(h);for e in &b.effects{e.src.feed(h);}}
            }
        }
    }
}
