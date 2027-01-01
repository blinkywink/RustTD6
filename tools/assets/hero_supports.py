"""Supports whose mutator does more than one thing or whose filter is in code (58.2), as the plain
support entries the game reads (`Support` in renderer/src/data.rs). Used by build_game_data.py. Each row: the fields that differ from a support without filters."""
import struct


def f32(x):
    return struct.unpack("f", struct.pack("f", x))[0]


# (One row each, from the model alone.)
TYPES = ("PyrotechnicsSupportModel",
         "ObynGlobalSupportModel", "PoplustSupportModel", "FreezeDurationSupportModel", "EziliSupportModel",
         "BananaCashIncreaseSupportModel", "AddBehaviorToTowerTypeSupportModel")


def hero_supports(kind, f, strings):
    """`f`: the model's fields; `strings(v)`: the strings of a referenced list."""
    icon = f.get("buffIconName") or None
    own = dict(id=f.get("mutatorId") or kind, icon=icon if f.get("showBuffIcon") else None,
               buff_name=f.get("buffLocsName") or "", buff_max=f.get("maxStackSize") or 0)
    own["global"] = bool(f.get("isGlobal"))
    # Gwendolin, level 5 (PyrotechnicsSupportFilter.FilterTowerModel @0x180e1e330).
    if kind == "PyrotechnicsSupportModel":
        return [dict(own, kind="pyro", mult=f["percentIncrease"], bases=[b], min_tiers=m)
                for b, m in (("MortarMonkey", [0, 0, 3]), ("WizardMonkey", [0, 3, 0]), ("TackShooter", [4, 0, 0]))]
    # Silas, level 5 (its filter, a tower with a Freeze or Chilled model, only matters for the icon).
    if kind == "FreezeDurationSupportModel":
        return [dict(own, kind="freeze_time", mult=f["multiplier"], icon_needs="freeze", bases=["IceMonkey", "Druid", "Mermonkey", "Corvus", "Skywarden"])]
    # Ezili, level 11 (EziliSupport.FilterTower @0x181050a70), in her range.
    if kind == "EziliSupportModel":
        return [dict(own, kind="necro_pierce", mult=f["necroPierceMultiplier"], id="EziliNecroPierce", bases=["WizardMonkey"])]
    # Benjamin, level 5 / 9: Banana Farms x-3-x+ (useTiers: a path tier of -1 asks for nothing).
    if kind == "BananaCashIncreaseSupportModel":
        tiers = [max(int(f.get(k) or 0), 0) for k in ("firstPathTier", "secondPathTier", "thirdPathTier")]
        return [dict(own, kind="cash_bonus", mult=f["multiplier"], icon_needs="cash", bases=["BananaFarm"], min_tiers=tiers if f.get("useTiers") else [0, 0, 0])]
    # Silas, level 2+: SilasIceFragments on the Ice Monkeys in his range (the tier's `ice_fragments`).
    if kind == "AddBehaviorToTowerTypeSupportModel" and f.get("mutationId") == "IceFragments":
        return [dict(own, kind="ice_fragments", id="IceFragments", bases=["IceMonkey"])]
    # Druid 0-0-4+, on the other Druids in range, one stack each.
    if kind == "PoplustSupportModel":
        return [dict(own, kind="poplust", mult=f["ratePercentIncrease"], add=f["piercePercentIncrease"],
                     stacks=f["maxStacks"], icon=icon, bases=["Druid"])]
    # Obyn, level 5 / 9 / 12 (ObynGlobalSupport.CheckTower @0x18107d840): the range and radius
    # mutators share mutatorIdRange.
    if kind == "ObynGlobalSupportModel":
        out = []

        def add(base, tiers, **kw):
            out.append(dict(own, bases=[base] if base else [], min_tiers=tiers, **{**kw, "global": True}))
        rng, rad = f.get("dotjRangeMultiplier") or 0.0, f.get("dotsProjectileRadius") or 0.0
        rate, cd = f.get("tornadoAttackCooldownReduction") or 0.0, f.get("mmAbilityCooldownMultiplier") or 0.0
        if rng > 0.0:
            for b, t in (("Druid", [0, 3, 0]), ("Skywarden", [3, 0, 0])):
                add(b, t, kind="range", mult=rng, id="ObynGlobalRange", range_life=True)
        if rad > 0.0:
            for b, t in (("Druid", [3, 0, 0]), ("Skywarden", [0, 3, 0])):
                add(b, t, kind="radius_all", mult=rad, id="ObynGlobalRange")
        if rate > 0.0:
            add("Druid", [3, 0, 0], kind="tornado_rate", mult=rate, id="ObynGlobalTornadoRate")
            for t in ([3, 0, 0], [0, 3, 0]):
                add("Skywarden", t, kind="rate", mult=rate, id="ObynGlobalAttackRate")
        if cd > 0.0:
            add(None, [0, 0, 0], kind="ability_cd", mult=f32(1.0 + cd), id="ObynGlobalCooldown", sets=[4])
        return out
    return []


def entry(row):
    """A whole support entry."""
    e = {"kind": "", "mult": 0.0, "add": 0.0, "id": "", "global": False, "radius": None, "self": False, "range_life": False,
         "only_paragon": False, "min_tiers": [0, 0, 0], "stacks": 1, "sets": [], "not_parent": False, "bases": [], "skins": [],
         "area_types": [], "highest_tier": None, "tier_cap": 5, "icon": None, "buff_name": "", "buff_max": 0}
    e.update(row)
    return e
