//! Continue after a defeat (the Defeat screen's Continue button, paid in Monkey Money).
use super::*;
impl Game{
    /// InGame.GetContinueCost (VERIFIED-DECOMP @0x180a7a700): the Monkey Money price by
    /// UnityToSimulation.GetCurrentRound (the 0-based round index): < 21 100, < 41 200, < 61 300,
    /// < 81 400, else 500.
    pub fn continue_cost(&self)->u32{
        match self.round{0..=20=>100,21..=40=>200,41..=60=>300,61..=80=>400,_=>500}
    }

    /// GameModel.continueEnabled: DisableContinueModModel is on CHIMPS (Clicks) and Deflation
    /// (data/modes.json); a sandbox can't be lost.
    pub fn continue_enabled(&self)->bool{
        // (A Custom match's noContinues: ApplyDCToGameModel's continueEnabled.)
        // (Nor after a mod's `end_match`.)
        self.match_result.is_none()&&!self.sandbox&&!matches!(self.game_mode(),"CHIMPS"|"Clicks"|"Deflation")&&!self.challenge.as_ref().is_some_and(|c|c.no_continues)
    }

    /// UnityToSimulation.ContinueAction_Impl (VERIFIED-DECOMP @0x181582d90):
    /// AddSharedCash(cost x 10, x 5 in Half Cash) split over the players, blockAutoPlay = true,
    /// Spawner.ResetRound (the lost round is played again from its start), gameStarted = false,
    /// DestroyAllBloons, ResetAbilityCooldowns, Simulation.ResetHealth (health = startingHealth,
    /// shield = startingShield, gameLost = false), DestroyAllProjectiles.
    pub fn continue_after_defeat(&mut self){
        let cost=self.continue_cost() as f64;
        let cash=cost*if self.game_mode()=="HalfCash"{5.0}else{10.0};
        if self.coop_wallets.is_some(){
            self.coop_save_actor();
            let had=self.wallets_now();
            if let Some(w)=&mut self.coop_wallets{w.shared(cash);}
            self.life_paid(had);
            self.coop_restore_cash();
        }else{
            // (Simulation.AddCash: the IMF loan takes its share of any income first.)
            self.add_cash(cash);
        }
        self.block_auto=true;
        // Spawner.ResetRound: spawnedRound = currentRound - 1, b4FirstWave, ClearRoundData.
        self.round_active=false;
        self.pending.clear();
        self.round_frame=0;
        self.emit_round=self.round;
        self.rounds_over.clear();
        self.clear_bloons();
        self.reset_cooldowns();
        self.lives=self.start_lives;
        self.shield=self.start_shield;
        self.game_over=false;
        if env_flag!("RRBTD6_NO_CONTINUEKEEP"){self.projectiles.clear(End::Removed);return;}
        if !env_flag!("RRBTD6_NO_DEFEATENDS"){self.end_on_defeat();}
        // VERIFIED-DECOMP P-CONTINUEKEEP: UnityToSimulation.DestroyAllProjectiles (58.2 @0x1807d79e0, here with its flag 0) passes over
        // a shot with the PowerProjectile behaviour (Road Spikes, MOAB Mines, Glue Traps ...) and one whose model has a
        // DontDestroyOnContinueModel (Pre-Game Prep's pile). RRBTD6_NO_CONTINUEKEEP: as before, all of this left out.
        self.projectiles.retain(End::Removed,|p|p.spec.boss_fx.is_some_and(|f|f[1]||f[3]));
    }

    /// VERIFIED-DECOMP P-DEFEATENDS: what the OnLost message ends (each OnDefeatScreen is registered in its Attatched, e.g. TowerExpire's
    /// 58.2 @0x1810e3520), for the models with endOnDefeatScreen / resetOnDefeatScreen / expireOnDefeatScreen: the Alchemist's Tonics
    /// (ActivateAttack @0x18112a610, IncreaseRange @0x18116c1a0, SwitchDisplay @0x18118fcd0), the Sniper Paragon's Single Out
    /// (ActivateAttackUntillXAttacks @0x18113de50), Total Transformation (MorphTower @0x181175cf0), the Fan Club (MonkeyFanClub
    /// @0x181173290, without a flag) and the Lord Phoenix (TowerExpire @0x1810e3760). Other abilities stay in use. Called from
    /// Continue: nothing runs between the defeat and it. RRBTD6_NO_DEFEATENDS.
    fn end_on_defeat(&mut self){
        for t in 0..self.towers.len(){
            let base=self.tower_defs[self.towers[t].def].0.clone();
            let round=self.round_clock;
            let tw=&mut self.towers[t];
            if let Some(s)=tw.sub.as_mut().filter(|s|s.spec.name=="LordPhoenix"){
                // (TowerExpire's time is up: `expire_subs` takes it in the next step.)
                s.born=round-(s.spec.lifespan*FPS) as i64;
            }
            if base=="Alchemist"{
                tw.temp.retain(|o|o.one_shot);
                tw.range_up=None;
            }
            if base=="Alchemist"||base=="WizardMonkey"{tw.look=None;}
            tw.temp.retain(|o|!o.until);
            if tw.fan.take().is_some(){tw.weapons.iter_mut().for_each(|w|w.alt_from=None);}
            // (Not DanD's or another hero's own form: MorphTowerModel.resetOnDefeatScreen is false there.)
            if tw.morph.is_some()&&base!="DanDMonke"{
                tw.morph=None;
                tw.morph_ended=self.sim_elapsed as u64;
                // (Its own weapons and DamageBasedAttackSpeed come back new, as when the time is up.)
                tw.weapons.clear();
                tw.rage=Default::default();
                tw.hit_damage=0.0;
                self.shover_seen=None;
                if !tw.randpos.is_empty(){tw.randpos.clear();self.random_pos_init(t);}
            }
        }
        self.fan_leaders.clear();
    }

    /// For the copy Review Map draws from (review.rs): no bloons, no shots. Never for the match itself.
    pub fn clear_for_picture(&mut self){
        self.clear_bloons();
        self.projectiles.clear(End::Removed);
    }
}

#[cfg(test)]mod tests{
    use super::*;
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn continue_prices_follow_the_round(){
        let mut g=tests_support::game();
        for (r,c) in [(1,100),(21,100),(22,200),(41,200),(42,300),(62,400),(81,400),(82,500),(140,500)]{g.round=r-1;assert_eq!(g.continue_cost(),c,"round {r}");}
    }
    /// P-DEFEATENDS and P-CONTINUEKEEP: a Tonic ends with the defeat, a Road Spikes pile is still there.
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn continue_ends_the_tonic_and_keeps_placed_powers(){
        let mut g=tests_support::game();g.cash=1e6;
        let alch=g.tower_defs.iter().position(|(n,_)|n=="Alchemist").unwrap();
        let t=tests_support::place_near(&mut g,alch,300.0);
        for _ in 0..4{assert!(g.upgrade(t,1));}
        g.round=30;g.start_round();
        g.towers[t].ability_cd.clear();
        let name=g.ability_groups().into_iter().next().unwrap().name;
        assert!(g.activate_ability(&name));
        g.step();
        assert!(g.towers[t].range_up.is_some()&&!g.towers[t].temp.is_empty());
        let on=g.track.pos(200.0);
        assert!(g.use_power("RoadSpikes",&serde_json::json!([{"type":"RoadSpikesModel"}]),on));
        g.lives=0.0;g.game_over=true;
        g.continue_after_defeat();
        assert_eq!(g.projectiles.iter().map(|p|p.pierce).collect::<Vec<_>>(),[20.0]);
        let tw=&g.towers[t];
        assert!(tw.range_up.is_none()&&tw.temp.is_empty()&&tw.look.is_none());
        assert!(tw.ability_cd.values().all(|c|*c==0.0));
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn review_map_draws_from_a_copy_without_bloons_and_leaves_the_match(){
        let mut g=tests_support::game();g.round=30;g.start_round();
        for _ in 0..400{g.step();if !g.bloons.is_empty(){break;}}
        let had=g.bloons.len();assert!(had>0);
        let mut review=crate::review::Review::default();review.enter();
        for _ in 0..2{review.swap_picture(&mut g);assert!(g.bloons.is_empty()&&g.projectiles.is_empty());review.swap_picture(&mut g);assert_eq!(g.bloons.len(),had);}
        review.opened();review.swap_picture(&mut g);assert_eq!(g.bloons.len(),had);review.swap_picture(&mut g);
    }
    #[test] #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]fn continue_refills_lives_and_replays_the_round(){
        let mut g=tests_support::game();g.round=40;g.round_active=true;g.lives=0.0;g.game_over=true;g.cash=10.0;
        g.continue_after_defeat();
        assert!(!g.game_over&&!g.round_active&&g.block_auto);
        assert_eq!(g.round,40);assert_eq!(g.lives,g.start_lives);assert_eq!(g.cash,2010.0);
        assert!(g.bloons.is_empty()&&g.pending.is_empty()&&g.projectiles.is_empty());
    }
}
