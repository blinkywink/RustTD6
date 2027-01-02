//! Co-op accounting and the compatibility cash/debt fields used by existing rules.
use super::*;
use rrbtd6_coop::economy::Wallets;
impl Game{
    pub(crate) fn coop_init_cash(&mut self,players:Vec<u8>)->Result<(),String>{
        if self.coop_wallets.is_none(){
            // Every player's inventory stocked alike (StockStandardTowerInventory runs for each):
            // the knowledge's free towers and first-buy discounts, each player their own.
            for &p in &players{self.coop_free[p as usize%4]=self.free_towers.clone();self.coop_discounts[p as usize%4]=self.sim_discounts.clone();}
            self.match_players=players.len().clamp(1,4) as u8;
            // Simulation.DistributeCash: each player's share doubled with their Double Cash (P-DOUBLECASH).
            self.coop_wallets=Some(Wallets::new_double(self.cash as f32,players,self.coop_double)?);self.coop_restore_cash();
        }Ok(())
    }
    /// A co-op match's starting cash grows with its players before it is split: LoadGame adds the mod
    /// CoopStandardCash<N> / CoopDeflationCash<N> (modes.json: StartingCashModModel changeBase 1100 /
    /// 1500 / 1800, Deflation 24000 / 25500 / 28000). Knowledge's cash and Half Cash stay on it. A cash
    /// that rules or a mod chose is left as it is.
    pub(crate) fn coop_start_cash(&mut self,players:usize){
        let Some((deflation,mult))=self.coop_stock_cash.take()else{return};
        if !(2..=4).contains(&players){return}
        let(one,more)=if deflation{(20000.0,[24000.0,25500.0,28000.0])}else{(650.0,[1100.0,1500.0,1800.0])};
        self.cash+=(more[players-2]-one)*mult;
    }
    /// How many started the match: the same on every player's machine, kept through leaving,
    /// rejoining and a loaded state (what a mod's difficulty for more players goes by).
    pub fn match_players(&self)->u8{self.match_players}
    pub(super) fn coop_save_actor(&mut self){
        if let Some(w)=&mut self.coop_wallets{if let Some(s)=w.actor{let i=s as usize;w.balances[i]=self.cash;w.debts[i]=self.debt;}}
    }
    pub(crate) fn coop_restore_cash(&mut self){
        if let Some(w)=&self.coop_wallets{
            if let Some(s)=w.actor{let i=s as usize;self.cash=w.balances[i];self.debt=w.debts[i];}
            else{self.cash=w.total();self.debt=w.debt();}
        }
    }
    pub(crate) fn coop_project_cash(&mut self,slot:u8){self.coop_view=Some(slot);if let Some(w)=&self.coop_wallets{self.cash=w.balances[slot as usize];self.free_towers=self.coop_free[slot as usize%4].clone();self.sim_discounts=self.coop_discounts[slot as usize%4].clone();}}
    pub(crate) fn coop_actor(&mut self,slot:u8){
        if let Some(w)=&mut self.coop_wallets{w.actor=Some(slot);self.free_towers=self.coop_free[slot as usize%4].clone();self.sim_discounts=self.coop_discounts[slot as usize%4].clone();}self.coop_restore_cash();
    }
    pub(crate) fn coop_end_actor(&mut self){
        self.coop_save_actor();
        if let Some(w)=&mut self.coop_wallets{if let Some(s)=w.actor.take(){self.coop_free[s as usize%4]=std::mem::take(&mut self.free_towers);self.coop_discounts[s as usize%4]=std::mem::take(&mut self.sim_discounts);}}
        self.coop_restore_cash();
    }
    pub(crate) fn cash_owner(&self,id:u64)->Option<u8>{
        let w=self.coop_wallets.as_ref()?;
        if let Some(s)=w.owners.get(&id){return Some(*s);}
        let mut parent=id;
        for _ in 0..8{
            parent=self.towers.iter().find(|t|t.id==parent)?.sub.as_ref()?.parent;
            if let Some(s)=w.owners.get(&parent){return Some(*s);}
        }None
    }
    /// Mod API (`ctx.player`): the player whose action is running, -1 for the step's own work in
    /// co-op, always 0 in single player. From replicated state only (never `coop_view`).
    pub(crate) fn mod_player(&self)->i64{
        match &self.coop_wallets{None=>0,Some(w)=>w.actor.map_or(-1,i64::from)}
    }
    /// Mod API: the player owning tower `id` (its creator's for a sub-tower); while it is being
    /// placed (not yet claimed), the acting player; else -1. Always 0 in single player.
    pub(crate) fn mod_tower_player(&self,id:u64)->i64{
        if self.coop_wallets.is_none(){return 0;}
        self.cash_owner(id).map_or_else(||self.mod_player(),i64::from)
    }
    /// Mod API: a player action's player: the actor, else tower `tower`'s owner, else -1.
    pub(crate) fn mod_actor_player(&self,tower:Option<u64>)->i64{
        match (self.mod_player(),tower){(-1,Some(id))=>self.mod_tower_player(id),(p,_)=>p}
    }
    /// Mod API (`players()`): the filled slots, `[0]` in single player.
    pub(crate) fn mod_players(&self)->Vec<u8>{
        self.coop_wallets.as_ref().map_or_else(||vec![0],|w|w.players.clone())
    }
    /// Mod API `cash` command (versus, `docs/dev/research/mod-versus.md` sec. 4.3): `amount` to
    /// `player`'s wallet; without one to the acting player's (as before), and outside an action in
    /// co-op split evenly among the players (it used to be lost: the step makes `g.cash` the
    /// wallets' total and never writes it back). Each wallet clamped to 0..1e12; no cash
    /// multiplier, no debt repayment. A player not in the match: nothing.
    pub(crate) fn mod_cash(&mut self,amount:f64,player:Option<u8>){
        let add=|c:&mut f64,v:f64|*c=(*c+v).clamp(0.0,1e12);
        let Some(w)=&self.coop_wallets else{
            if player.is_none_or(|p|p==0){add(&mut self.cash,amount);}
            return;
        };
        match (player,w.actor){
            (None,Some(_))=>add(&mut self.cash,amount),
            (Some(p),Some(a)) if p==a=>add(&mut self.cash,amount),
            _=>{
                if player.is_some_and(|p|!w.players.contains(&p)){return;}
                self.coop_save_actor();
                if let Some(w)=&mut self.coop_wallets{
                    let to=player.map_or_else(||w.players.clone(),|p|vec![p]);
                    let share=amount/to.len() as f64;
                    for p in to{add(&mut w.balances[p as usize],share);}
                }
                self.coop_restore_cash();
            },
        }
    }
    /// Mod API `place_tower` with `player` (versus, sec. 4.3): bought and placed as that player
    /// would (their cash, free towers, discounts and placement area; refused if they can't), and
    /// theirs (`Wallets::owners`, which the replica's claim and step take up). Inside another
    /// player's action that player is set aside and back after. Single player: only 0. Without
    /// `player`: as before (the acting player's).
    pub(crate) fn mod_place_tower(&mut self,def:usize,pos:[f32;2],player:Option<u8>)->bool{
        let Some(p)=player else{return self.place(def,pos)};
        let Some(w)=&self.coop_wallets else{return p==0&&self.place(def,pos)};
        if !w.players.contains(&p){return false;}
        let prev=w.actor;
        if prev==Some(p){return self.mod_place_owned(def,pos,p);}
        // (Outside an action the step's own free towers / discounts are kept as they were.)
        let saved=prev.is_none().then(||(std::mem::take(&mut self.free_towers),std::mem::take(&mut self.sim_discounts)));
        if prev.is_some(){self.coop_end_actor();}
        self.coop_actor(p);
        let placed=self.mod_place_owned(def,pos,p);
        self.coop_end_actor();
        match (prev,saved){(Some(a),_)=>self.coop_actor(a),(None,Some((f,d)))=>{self.free_towers=f;self.sim_discounts=d;},_=>{}}
        placed
    }
    /// Mod API `upgrade_tower`: buys tower `id`'s next upgrade on `path` as the player would (their
    /// cash and discounts; refused if they can't, the upgrade isn't allowed, or with `player` the
    /// tower isn't theirs). Without `player`: the acting player's, as a bought upgrade is. Some((what
    /// it cost, the player)) when bought.
    pub(crate) fn mod_upgrade_tower(&mut self,id:u64,path:u8,player:Option<u8>)->Option<(f64,i64)>{
        let t=self.towers.iter().position(|t|t.id==id&&t.sub.is_none())?;
        if path>2{return None;}
        let path=path as usize;
        let cost=self.next_upgrade(t,path)?.1;
        let Some(p)=player else{
            let by=self.mod_actor_player(Some(id));
            return self.upgrade(t,path).then_some((cost,by));
        };
        if self.mod_tower_player(id)!=p as i64{return None;}
        let Some(w)=&self.coop_wallets else{return (p==0&&self.upgrade(t,path)).then_some((cost,0))};
        if !w.players.contains(&p){return None;}
        let prev=w.actor;
        if prev==Some(p){return self.upgrade(t,path).then_some((cost,p as i64));}
        let saved=prev.is_none().then(||(std::mem::take(&mut self.free_towers),std::mem::take(&mut self.sim_discounts)));
        if prev.is_some(){self.coop_end_actor();}
        self.coop_actor(p);
        let done=self.upgrade(t,path);
        self.coop_end_actor();
        match (prev,saved){(Some(a),_)=>self.coop_actor(a),(None,Some((f,d)))=>{self.free_towers=f;self.sim_discounts=d;},_=>{}}
        done.then_some((cost,p as i64))
    }
    fn mod_place_owned(&mut self,def:usize,pos:[f32;2],p:u8)->bool{
        let before=self.towers.len();
        if !self.place(def,pos){return false;}
        let made:Vec<u64>=self.towers[before..].iter().filter(|t|t.sub.is_none()).map(|t|t.id).collect();
        if let Some(w)=&mut self.coop_wallets{for id in made{w.owners.insert(id,p);}}
        true
    }
    /// Mod API `end_match`: the first one ends the match; later ones are ignored. `winners`
    /// (slots) win and every other player in the match loses; `losers` lose and the others win;
    /// neither: everyone loses. Slots not in the match are left out.
    pub(crate) fn mod_end_match(&mut self,winners:Option<&[u8]>,losers:Option<&[u8]>){
        if self.match_result.is_some(){return;}
        let bits=|s:&[u8]|s.iter().fold(0u8,|m,&p|m|1u8.checked_shl(p as u32).unwrap_or(0));
        let all=bits(&self.mod_players());
        let won=match (winners,losers){(Some(w),_)=>bits(w)&all,(None,Some(l))=>all&!bits(l),(None,None)=>0};
        self.match_result=Some(won);
    }
    /// Presentation: whether co-op slot `slot` won a mod-ended match (None: not ended by a mod).
    pub(crate) fn mod_won(&self,slot:u8)->Option<bool>{self.match_result.map(|m|m>>slot.min(7)&1==1)}
    /// Mod API (`cash_of`): player `slot`'s cash; None for a slot not in the match.
    pub(crate) fn mod_cash_of(&self,slot:u8)->Option<f64>{
        match &self.coop_wallets{
            None=>(slot==0).then_some(self.cash),
            Some(w)=>w.players.contains(&slot).then(||if w.actor==Some(slot){self.cash}else{w.balances[slot as usize]}),
        }
    }
    /// Presentation only (never the simulation): the local co-op slot, 0 in single player.
    pub(crate) fn mod_view_slot(&self)->u8{self.coop_view.unwrap_or(0)}
    /// Whether tower `id` is the shown player's (always in single player).
    pub(crate) fn is_mine(&self,id:u64)->bool{
        match (&self.coop_wallets,self.coop_view){(Some(_),Some(v))=>self.cash_owner(id)==Some(v),_=>true}
    }
    /// Tower.owner equal for towers `a` and `b` (always in single player).
    pub(crate) fn same_player(&self,a:u64,b:u64)->bool{self.coop_wallets.is_none()||self.cash_owner(a)==self.cash_owner(b)}
    pub(crate) fn cash_for_tower(&self,id:u64)->f64{
        self.cash_owner(id).and_then(|s|self.coop_wallets.as_ref().map(|w|w.balances[s as usize])).unwrap_or(self.cash)
    }
    /// The profile's Cash Generated: what each wallet got since it held `had` (after its loan's share).
    pub(super) fn life_paid(&mut self,had:[f64;rrbtd6_coop::MAX_PLAYERS]){
        let Some(w)=&self.coop_wallets else{return;};
        for (l,(now,had)) in self.life.iter_mut().zip(w.balances.iter().zip(had)){l.cash+=(now-had).dmax(0.0);}
    }
    pub(super) fn wallets_now(&self)->[f64;rrbtd6_coop::MAX_PLAYERS]{self.coop_wallets.as_ref().map_or([0.0;rrbtd6_coop::MAX_PLAYERS],|w|w.balances)}
    pub(crate) fn coop_credit(&mut self,owner:Option<u64>,amount:f64){
        self.coop_save_actor();let had=self.wallets_now();let slot=owner.and_then(|id|self.cash_owner(id));
        if let Some(w)=&mut self.coop_wallets{let value=amount*self.cash_mult;if let Some(s)=slot{w.credit(s,value);}else{w.shared(value);}}
        self.life_paid(had);self.coop_restore_cash();
    }
    /// AddCash / AddSharedCash with allowDoubleCash: the owner's share, or each player's share of a
    /// shared amount, doubled for a player with Double Cash (P-DOUBLECASH).
    pub(super) fn coop_credit_x2(&mut self,owner:Option<u64>,amount:f64){
        self.coop_save_actor();let had=self.wallets_now();let slot=owner.and_then(|id|self.cash_owner(id));let dbl=self.coop_double;
        if let Some(w)=&mut self.coop_wallets{let value=amount*self.cash_mult;
            if let Some(s)=slot{w.credit(s,if dbl[s as usize%4]{value+value}else{value});}
            else{let share=value/w.players.len() as f64;for i in 0..w.players.len(){let p=w.players[i];w.credit(p,if dbl[p as usize%4]{share+share}else{share});}}}
        self.life_paid(had);self.coop_restore_cash();
    }
    pub(super) fn earn_for(&mut self,owner:u64,amount:f64){
        if self.coop_wallets.is_some(){self.coop_credit(Some(owner),amount);}else{self.earn(amount);}
    }
    /// Simulation.AddCash of `amount` as it is to tower `id`'s player: no mode multiplier, the
    /// player's loan takes its share (P-LOANLIST, `earn`).
    pub(super) fn add_cash_for(&mut self,id:u64,amount:f64){
        if self.coop_wallets.is_none(){self.add_cash(amount);return;}
        self.coop_save_actor();let had=self.wallets_now();let slot=self.cash_owner(id).or_else(||self.coop_wallets.as_ref().and_then(|w|w.actor));
        if let Some(w)=&mut self.coop_wallets{if let Some(s)=slot{w.credit(s,amount);}else{w.shared(amount);}}
        self.life_paid(had);self.coop_restore_cash();
    }
    /// Simulation.AddSharedCash of `amount` as it is: no mode multiplier, split over the players.
    pub(crate) fn add_cash_shared(&mut self,amount:f64){
        if self.coop_wallets.is_none(){self.add_cash(amount);return;}
        self.coop_save_actor();let had=self.wallets_now();
        if let Some(w)=&mut self.coop_wallets{w.shared(amount);}
        self.life_paid(had);self.coop_restore_cash();
    }
    /// ImfLoan.HasImfLoanDebt (VERIFIED-DECOMP 58.2 @0x181169ec0): a loan tower `id` made is still owed.
    pub(super) fn owes_loan(&self,id:u64)->bool{
        self.coop_wallets.as_ref().map_or(&self.loans,|w|&w.loans).iter().any(|l|l.tower==id)
    }
    pub(super) fn coop_loan(&mut self,id:u64,amount:f64,repayment:f64){
        self.coop_save_actor();let had=self.wallets_now();let slot=self.cash_owner(id).or_else(||self.coop_wallets.as_ref().and_then(|w|w.actor));
        if let (Some(w),Some(s))=(&mut self.coop_wallets,slot){w.borrow(s,id,amount,repayment);}self.life_paid(had);self.coop_restore_cash();
    }
    /// A pickup's cash to its owner. VERIFIED-DECOMP P-CASHDOUBLEABLE: Cash.Pickup (58.2 @0x180fbf2c0) and Exhausted
    /// (@0x180fbec90) hand CashModel.isDoubleable (+0x4b) to AddCash as allowDoubleCash, and show their text x2 for a
    /// player who has Double Cash. RRBTD6_NO_CASHDOUBLEABLE.
    fn earn_pickup(&mut self,owner:u64,amount:f64,doubleable:bool){
        match (self.coop_wallets.is_some(),doubleable){
            (_,false)=>self.earn_for(owner,amount),
            (true,true)=>self.coop_credit_x2(Some(owner),amount),
            (false,true)=>{self.earn_x2(amount);}
        }
    }
    fn pickup_doubleable(pr:&Projectile)->bool{
        pr.spec.cash.as_ref().is_some_and(|c|c.doubleable)&&std::env::var_os("RRBTD6_NO_CASHDOUBLEABLE").is_none()
    }
    fn pickup_shown(&self,owner:u64,amount:f64,doubleable:bool)->String{
        let twice=doubleable&&if self.coop_wallets.is_some(){self.cash_owner(owner).is_some_and(|s|self.coop_double[s as usize%4])}else{self.double_cash};
        format!("+${}",crate::tower_xp::format_n0(if twice{2.0*amount}else{amount}.floor()))
    }
    /// P-SALVAGE: an uncollected pickup's share as it goes (f32: salvage x the cash), no lives draw.
    pub(super) fn collect_salvage(&mut self,pr:&Projectile,salvage:f32){
        let v=(pr.value as f32*salvage) as f64;
        // (Cash.Exhausted, VERIFIED-DECOMP 58.2 @0x180fbec90, shows its text too.)
        let doubleable=Self::pickup_doubleable(pr);
        let paid=v*self.shown_cash();
        self.pickup_text(pr,self.pickup_shown(pr.owner,paid,doubleable));
        if let Some(t)=self.towers.iter_mut().find(|t|t.id==pr.owner){t.cash_earned+=paid;}
        self.stats.eco+=paid;
        if let Some(slot)=self.cash_owner(pr.owner){self.coop_stats[slot as usize].eco+=paid;}
        self.earn_pickup(pr.owner,v,doubleable);
    }
    pub(super) fn collect_projectile_cash(&mut self,pr:&Projectile){
        // Lives.Pickup (VERIFIED-DECOMP @0x180ccbf70): get_Amount (@0x180ccc140) = NextDouble x (maximum -
        // minimum) + minimum, a synced draw every time, AddHealth((int)amount) (recording
        // helipilot_040_ab_mk rt 428: the Support Chinook's lives crate).
        let doubleable=Self::pickup_doubleable(pr);
        let paid=pr.value*self.shown_cash();
        if let Some((lo,hi))=pr.spec.cash.as_ref().filter(|c|c.lives>0.0||c.lives_max>0.0).map(|c|(c.lives,c.lives_max)){
            let before=self.lives;
            let d=self.synced_double();let a=(d*(hi-lo) as f64+lo as f64) as f32;self.add_lives(a as i32 as f64);
            // (Its text: "+" and the lives it added.)
            self.pickup_text(pr,format!("+{}",crate::tower_xp::format_n0((self.lives-before).floor())));
        }else{self.pickup_text(pr,self.pickup_shown(pr.owner,paid,doubleable));}
        if let Some(t)=self.towers.iter_mut().find(|t|t.id==pr.owner){t.cash_earned+=paid;}
        // The end screens' Cash Generated (ecoEarned): a 0-0-3 Farm's 1,260 over rounds 39-41.
        self.stats.eco+=paid;
        // (Co-op: each player's own ecoEarned, for CalloutMonkeyFinancier.)
        if let Some(slot)=self.cash_owner(pr.owner){self.coop_stats[slot as usize].eco+=paid;}
        // P-DOUBLECASH: Cash.Pickup (@0x180fbf2c0): the base by AddCash with CashModel.isDoubleable
        // (false in every model), the bonus with distributeBonusIncome by AddSharedCash, doubled.
        if self.coop_wallets.is_none(){
            if self.double_cash&&!doubleable&&pr.spec.cash.as_ref().is_some_and(|c|c.bonus_shared){self.earn(pr.cash_base);self.earn_x2(pr.value-pr.cash_base);}
            else{self.earn_pickup(pr.owner,pr.value,doubleable);}
            return;
        }
        if pr.spec.cash.as_ref().is_some_and(|c|c.bonus_shared){
            self.earn_pickup(pr.owner,pr.cash_base,doubleable);self.earn_x2(pr.value-pr.cash_base);
        }else{self.earn_pickup(pr.owner,pr.value,doubleable);}
    }
}

#[cfg(test)]mod tests{
    use super::*;
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn the_player_count_is_the_starts(){
        let mut g=tests_support::game();assert_eq!(g.match_players(),1);
        g.coop_init_cash(vec![0,1]).unwrap();let both=g.coop_digest();assert_eq!(g.match_players(),2);
        assert!(g.coop_wallets.as_mut().unwrap().remove(1));g.coop_init_cash(vec![0]).unwrap();
        assert_eq!(g.match_players(),2);assert_ne!(g.coop_digest(),both);
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_coop_match_starts_with_the_games_total_for_its_players(){
        for (players,total) in [(1,650.0),(2,1100.0),(3,1500.0),(4,1800.0)]{
            let mut g=tests_support::game();g.cash=650.0;g.coop_stock_cash=Some((false,1.0));
            g.coop_start_cash(players);assert_eq!(g.cash,total);
            // Once: a second call (a state already prepared) adds nothing.
            g.coop_start_cash(players);assert_eq!(g.cash,total);
        }
        // An odd total splits as DistributeCash does (the first players one more).
        let mut g=tests_support::game();g.cash=650.0;g.coop_stock_cash=Some((false,1.0));g.coop_start_cash(3);g.cash+=2.0;g.coop_init_cash(vec![0,1,2]).unwrap();
        assert_eq!(g.coop_wallets.as_ref().unwrap().balances[..3],[501.0,501.0,500.0]);
        // Half Cash, Deflation; a cash chosen by rules or a mod (no stock mark) stays.
        let mut g=tests_support::game();g.cash=325.0;g.coop_stock_cash=Some((false,0.5));g.coop_start_cash(2);assert_eq!(g.cash,550.0);
        g.cash=20000.0;g.coop_stock_cash=Some((true,1.0));g.coop_start_cash(4);assert_eq!(g.cash,28000.0);
        g.cash=2000.0;g.coop_stock_cash=None;g.coop_start_cash(4);assert_eq!(g.cash,2000.0);
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn income_and_loans_stay_with_the_producer_after_sale(){
        let mut g=tests_support::game();g.cash=650.0;g.coop_init_cash(vec![0,1]).unwrap();
        g.coop_wallets.as_mut().unwrap().owners.insert(42,1);
        g.earn(1.0);g.earn_for(42,20.0);
        assert_eq!(g.coop_wallets.as_ref().unwrap().balances,[325.5,345.5,0.0,0.0]);
        g.coop_actor(0);g.coop_loan(42,100.0,0.5);g.earn_for(42,20.0);g.coop_end_actor();
        let w=g.coop_wallets.as_ref().unwrap();
        assert_eq!(w.balances,[325.5,455.5,0.0,0.0]);assert_eq!(w.debts,[0.0,90.0,0.0,0.0]);
        assert_eq!(g.cash_for_tower(42),455.5);
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn local_hud_projection_never_changes_authoritative_money_or_checksum(){
        let mut g=tests_support::game();g.cash=650.0;g.coop_init_cash(vec![0,1]).unwrap();
        g.coop_wallets.as_mut().unwrap().owners.insert(42,1);g.earn_for(42,20.0);
        let hash=g.coop_digest();g.coop_project_cash(0);assert_eq!(g.cash,325.0);assert_eq!(g.coop_digest(),hash);
        g.coop_project_cash(1);assert_eq!(g.cash,345.0);assert_eq!(g.coop_digest(),hash);
        g.coop_actor(0);g.cash-=100.0;g.coop_end_actor();
        assert_eq!(g.coop_wallets.as_ref().unwrap().balances,[225.0,345.0,0.0,0.0]);assert_eq!(g.cash,570.0);
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn an_ally_collecting_bananas_pays_the_farm_owner_and_banks_do_too(){
        let mut g=tests_support::game();let farm=g.tower_defs.iter().position(|(n,_)|n=="BananaFarm").unwrap();
        let at=(-28..=28).flat_map(|x|(-20..=20).map(move |z|[x as f32*5.0,z as f32*5.0])).find(|&p|g.can_place(farm,p)).expect("farm placement");
        assert!(g.place(farm,at));let t=g.towers.len()-1;let id=g.towers[t].id;
        g.cash=650.0;g.coop_init_cash(vec![0,1]).unwrap();g.coop_wallets.as_mut().unwrap().owners.insert(id,1);
        g.start_round();
        for _ in 0..600{g.step();if !g.projectiles.is_empty(){break;}}
        let index=g.projectiles.iter().position(|p|p.owner==id&&p.spec.cash.is_some()).expect("farm emits a cash projectile");
        let mut pr=g.projectiles.swap_remove(index,End::Removed);pr.moving=0.0;let at=pr.pos;let value=pr.value;assert!(value>0.0);
        g.towers[t].bank=123.9;
        let before=g.coop_wallets.as_ref().unwrap().balances;g.coop_actor(1);g.collect_bank(t);g.coop_end_actor();
        let after=g.coop_wallets.as_ref().unwrap().balances;assert_eq!(after[0],before[0]);assert_eq!(after[1],before[1]+123.9f32 as f64);
        // The source can disappear before its last banana is collected.
        g.towers.clear();g.projectiles.clear(End::Removed);g.projectiles.push(pr);
        let before=g.coop_wallets.as_ref().unwrap().balances;g.coop_actor(0);g.collect_cash(at);g.coop_end_actor();
        let after=g.coop_wallets.as_ref().unwrap().balances;assert_eq!(after[0],before[0]);assert_eq!(after[1],before[1]+value);
    }
}
