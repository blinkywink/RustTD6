"""/setup: compare layout.json with the server and add what's missing."""
import re
from dataclasses import dataclass, field
from typing import Callable

import discord
from discord import app_commands
from discord.ext import commands

import confirm
import ops
import store

COMMUNITY_HELP = (
    "Turn on Community first, because Discord only allows forum channels with it. It means agreeing to Discord's "
    "community guidelines, so that part is yours:\n"
    "1. Open **Server Settings** and pick **Enable Community**.\n"
    "2. Press **Get Started** and let it make the rules and updates channels for you.\n"
    "3. Press **Finish Setup**, then run `/setup` again."
)


def fill_in(text, known):
    """Turn {#bugs} into a real channel link, or plain #bugs if there's no such channel."""
    def link(found):
        channel_id = known.get(found[1], {}).get("id")
        return f"<#{channel_id}>" if channel_id else f"#{found[1]}"
    return re.sub(r"\{#([^}]+)\}", link, text)


def plain(text):
    return re.sub(r"\{(#[^}]+)\}", r"\1", text)


@dataclass
class Plan:
    actions: list = field(default_factory=list)   # adds things, or changes what the bot made itself
    optional: list = field(default_factory=list)  # moves things that were already there, only if asked to
    notes: list = field(default_factory=list)
    adopt: Callable = lambda: None                # remembers what was already there, once the owner says go

    def texts(self, tidy):
        return [a.text for a in self.actions + (self.optional if tidy else [])]


async def make_plan(bot, guild):
    """Compare layout.json with the server. Nothing is changed here."""
    want, state, plan = store.layout(), bot.state, Plan()
    known, sections = state.setdefault("channels", {}), state.setdefault("sections", {})
    actions, notes, adopt, adopt_sections = plan.actions, plan.notes, {}, {}
    # fetch_channels gives fresh copies; use the cached twin when there is one, so later edits stay in sync
    everything = [guild.get_channel(c.id) or c for c in await guild.fetch_channels()]
    channels = [c for c in everything if not isinstance(c, discord.CategoryChannel)]
    categories = [c for c in everything if isinstance(c, discord.CategoryChannel)]
    by_id = {c.id: c for c in everything}

    # ---- sections, which Discord calls categories
    titles = {s["key"]: store.section_name(want, s) for s in want.get("sections", [])}

    def remember_section(key, category_id):
        sections[key] = {"id": category_id, "name": titles[key]}
        state.save()

    for key, title in titles.items():
        saved = sections.get(key)
        if saved and saved["id"] not in by_id:
            notes.append(f"The section **{title}** was deleted, so I'm leaving it out.")
        elif saved:
            if title != saved["name"]:
                actions.append(ops.rename_section(by_id[saved["id"]], title, after=lambda c, k=key: remember_section(k, c.id)))
        else:
            same = next((c for c in categories if ops.norm(c.name) == ops.norm(title)), None)
            if same:
                adopt_sections[key] = same.id
                notes.append(f"The section **{same.name}** is already there, so I'm keeping it.")
            else:
                actions.append(ops.add_section(guild, title, after=lambda c, k=key: remember_section(k, c.id)))

    def section_id(key):
        return sections.get(key, {}).get("id") or adopt_sections.get(key)

    def usable(key):
        return key in titles and not (key in sections and sections[key]["id"] not in by_id)

    def finder(key):
        async def find_category():
            category_id = section_id(key)
            return guild.get_channel(category_id) or await guild.fetch_channel(category_id)
        return find_category

    # ---- channels
    def find(entry):
        wanted_voice = entry["kind"] == "voice"
        same = [c for c in channels if ops.norm(c.name) == ops.norm(entry["name"])
                and (ops.kind_of(c) == "voice") == wanted_voice]
        if entry["key"] == "rules" and guild.rules_channel and guild.rules_channel.id in by_id and not same:
            if "rule" in guild.rules_channel.name.lower():
                return by_id[guild.rules_channel.id]
        return same[0] if same else None

    def remember(entry, channel_id, mine=None, section=None):
        before = known.get(entry["key"], {})
        known[entry["key"]] = {"id": channel_id, "name": entry["name"], "topic": entry.get("topic", ""),
                               "tags": [t["name"] for t in entry.get("tags", [])],
                               "mine": before.get("mine", False) if mine is None else mine,
                               "section": section or before.get("section")}
        state.save()

    def plan_move(entry, channel, mine):
        key = entry.get("section")
        if not usable(key) or known.get(entry["key"], {}).get("section") == key:
            return
        if channel.category_id and channel.category_id == section_id(key):
            return
        (actions if mine else plan.optional).append(ops.move_channel(
            channel, titles[key], finder(key), after=lambda c, e=entry, k=key: remember(e, c.id, section=k)))

    for entry in want["channels"]:
        saved = known.get(entry["key"])
        if saved and saved["id"] not in by_id:
            notes.append(f"**#{entry['name']}** was deleted or hidden from me, so I'm leaving it out.")
            continue
        if saved:
            channel = by_id[saved["id"]]
            had = saved.get("tags", [])
            topic = entry.get("topic", "")
            change = ops.edit_channel(
                channel,
                new_name=entry["name"] if entry["name"] != saved["name"] else None,
                topic=topic if topic != saved["topic"] else None,
                add_tags=[t for t in entry.get("tags", []) if t["name"] not in had],
                after=lambda c, e=entry: remember(e, c.id))
            if change:
                actions.append(change)
            plan_move(entry, channel, saved.get("mine", False))
            continue
        channel = find(entry)
        if channel:
            adopt[entry["key"]] = (entry, channel.id)
            kind = ops.kind_of(channel)
            odd = f" (it's a {kind} channel, I'd have made it a {entry['kind']} one)" if kind != entry["kind"] else ""
            notes.append(f"**{ops.shown(channel)}** is already there{odd}, so I'm keeping it.")
            plan_move(entry, channel, False)
            continue
        if guild.rules_channel is None and "COMMUNITY" in guild.features and entry["key"] == "rules":
            notes.append("I can't see your rules channel, so I'm not making a second one. Let my role see it.")
            continue
        key = entry.get("section") if usable(entry.get("section")) else None
        actions.append(ops.add_channel(
            guild, entry["name"], entry["kind"], entry.get("topic", ""), entry.get("only_owner_posts", False),
            tags=entry.get("tags", ()), after=lambda c, e=entry, k=key: remember(e, c.id, mine=True, section=k),
            under=titles.get(key), find_category=finder(key) if key else None))

    # New sections land under the ones Discord makes for every server, so offer to put them on top, once.
    others = [c for c in categories if c.id not in {section_id(k) for k in titles}]
    if titles and others and not state.get("sections_on_top"):
        async def put_on_top():
            now = sorted((c for c in await guild.fetch_channels() if isinstance(c, discord.CategoryChannel)),
                         key=lambda c: (c.position, c.id))
            ours = [section_id(k) for k in titles]
            order = [i for i in ours if any(c.id == i for c in now)] + [c.id for c in now if c.id not in ours]
            await guild._state.http.bulk_channel_update(
                guild.id, [{"id": i, "position": n} for n, i in enumerate(order)], reason="asked for by the server owner")
            state["sections_on_top"] = True
            state.save()
        plan.optional.append(ops.Action("Put the new sections above " + " and ".join(f"**{c.name}**" for c in others), put_on_top))

    # ---- the rules message goes in once every channel it links to exists
    rules_text = want["rules_text"]
    rules_entry = next((e for e in want["channels"] if e["key"] == "rules"), None)
    if rules_entry and "rules_text" not in state:
        saved_id = known.get("rules", {}).get("id") or adopt.get("rules", (None, None))[1]
        channel = by_id.get(saved_id)
        empty = channel is None or await is_empty(channel)
        if any(n.startswith("I can't see your rules") for n in notes) or (known.get("rules") and channel is None):
            pass
        elif channel and ops.kind_of(channel) not in ("text", "announcement"):
            notes.append(f"I can't post the rules in **#{channel.name}**, because it isn't a text channel.")
        elif not empty:
            notes.append(f"**#{channel.name}** already has messages, so I won't post my rules there. "
                         "`/rules` posts them if you want.")
        else:
            actions.append(rules_action(bot, guild, channel, rules_text))
    elif rules_entry and state["rules_text"] != rules_text:
        change = await change_rules(bot, guild, rules_text)
        if change:
            actions.append(change)
        else:
            notes.append("My rules message is gone, so I can't update it. `/rules` posts a new one.")

    # ---- roles
    done, roles = state.setdefault("made", []), state.setdefault("roles", {})
    for role in want.get("roles", []):
        key, color, saved = role["key"], role.get("color"), roles.get(role["key"])

        def remember_role(made, key=key, color=color):
            roles[key] = {"id": made.id, "color": color}
            if key not in done:
                done.append(key)
            state.save()
        same = next((r for r in guild.roles if ops.norm(r.name) == ops.norm(role["name"])), None)
        if saved or key in done:
            live = guild.get_role(saved["id"]) if saved else same
            new_color = color and (color != saved["color"] if saved else live and not live.colour.value)
            if live and new_color:
                actions.append(ops.color_role(live, color, after=remember_role))
        elif same:
            notes.append(f"There's already a **{same.name}** role, so I'm keeping it.")
        else:
            actions.append(ops.add_role(guild, role["name"], role.get("permissions", ()), after=remember_role,
                                        color=color, give_to=role.get("give_to", ())))

    actions += await automod_actions(guild, want.get("automod", {}), done, state, notes)

    def adopt_all():
        for key, category_id in adopt_sections.items():
            remember_section(key, category_id)
        for entry, channel_id in adopt.values():
            remember(entry, channel_id, mine=False)

    plan.adopt = adopt_all
    return plan


async def is_empty(channel):
    if not isinstance(channel, discord.TextChannel):
        return False
    if not channel.permissions_for(channel.guild.me).read_message_history:
        return False
    async for message in channel.history(limit=20):
        if message.type in (discord.MessageType.default, discord.MessageType.reply):
            return False
    return True


def rules_action(bot, guild, channel, text):
    """`channel` is None when #rules itself is still on the list to be made."""
    async def run():
        target = channel or guild.get_channel(bot.state["channels"]["rules"]["id"])
        if target is None:  # just made, and the news of it hasn't arrived over the gateway yet
            target = await guild.fetch_channel(bot.state["channels"]["rules"]["id"])

        def after(sent):
            bot.state.update(rules_text=text, rules_message={"channel": sent.channel.id, "id": sent.id})
            bot.state.save()
        await ops.post(target, fill_in(text, bot.state["channels"]), after=after).run()

    first = ""
    if channel and not channel.permissions_for(guild.me).send_messages:
        first = " (I'll give myself permission to post there first)"
    return ops.Action(f"Post these rules in **#{channel.name if channel else 'rules'}**{first}:\n{ops.quote(plain(text), 2000)}", run)


async def rules_message(bot, guild):
    saved = bot.state.get("rules_message")
    channel = guild.get_channel(saved["channel"]) if saved else None
    try:
        return await channel.fetch_message(saved["id"]) if channel else None
    except (discord.NotFound, discord.Forbidden):
        return None


async def change_rules(bot, guild, text):
    message = await rules_message(bot, guild)
    if not message:
        return None

    def after(_text):
        bot.state["rules_text"] = text
        bot.state.save()
    # Some of the channels it links to may only get made earlier in the same plan.
    return ops.edit_message(message, plain(text), "the rules", after=after,
                            fill=lambda _shown: fill_in(text, bot.state["channels"]))


async def automod_actions(guild, want, done, state, notes):
    kinds, out = discord.AutoModRuleTriggerType, []
    wanted = []
    if want.get("spam") and "automod-spam" not in done:
        wanted.append(("automod-spam", "Block spam", kinds.spam, discord.AutoModTrigger(type=kinds.spam),
                       "Turn on AutoMod's spam filter"))
    limit = want.get("mention_limit")
    if limit and "automod-mentions" not in done:
        wanted.append(("automod-mentions", "Block mention spam", kinds.mention_spam,
                       discord.AutoModTrigger(type=kinds.mention_spam, mention_limit=limit, mention_raid_protection=True),
                       f"Block messages that tag more than {limit} people or roles"))
    if not wanted:
        return out
    there = {rule.trigger.type for rule in await guild.fetch_automod_rules()}
    for key, name, kind, trigger, text in wanted:
        if kind in there:
            notes.append(f"AutoMod already has a \"{name.lower()}\" rule, so I won't touch it.")
            continue

        async def run(key=key, name=name, trigger=trigger):
            await guild.create_automod_rule(
                name=name, event_type=discord.AutoModRuleEventType.message_send, trigger=trigger, enabled=True,
                actions=[discord.AutoModRuleAction(type=discord.AutoModRuleActionType.block_message)],
                reason="asked for by the server owner")
            done.append(key)
            state.save()
        out.append(ops.Action(text, run))
    return out


def missing_permissions(guild):
    have = guild.me.guild_permissions
    return [name for name, on in ops.PERMS if on and not getattr(have, name)]


class Setup(commands.Cog):
    def __init__(self, bot):
        self.bot = bot

    @commands.Cog.listener()
    async def on_guild_channel_delete(self, channel):
        for part in ("channels", "sections"):
            for saved in self.bot.state.get(part, {}).values():
                if saved["id"] == channel.id:
                    saved["id"] = 0  # remembered as deleted, so /setup doesn't bring it back
                    self.bot.state.save()

    @app_commands.command(description="Set up the channels, rules, role and spam filter. Shows the plan first.")
    async def setup(self, interaction: discord.Interaction):
        guild = interaction.guild
        await interaction.response.defer(ephemeral=True, thinking=True)
        missing = missing_permissions(guild)
        if missing:
            return await confirm.say(interaction, "I'm missing some permissions: " + ", ".join(m.replace("_", " ") for m in missing)
                                     + f".\nOpen this link and add me again, it keeps everything else:\n<{self.bot.invite_link()}>")
        needs = any(c["kind"] in ("forum", "announcement") for c in store.layout()["channels"])
        if needs and "COMMUNITY" not in guild.features:
            return await confirm.say(interaction, COMMUNITY_HELP)

        plan = await make_plan(self.bot, guild)
        told = "\n\nLeaving alone:\n" + "\n".join("- " + n for n in plan.notes) if plan.notes else ""

        def start():  # from here on this is the server I look after
            self.bot.state["guild_id"] = guild.id
            self.bot.allowed = {guild.id}
            plan.adopt()
            self.bot.state.save()

        if not plan.actions and not plan.optional:
            start()
            return await confirm.say(interaction, f"**{guild.name}** already matches the plan. Nothing to do." + told)

        async def recheck(tidy):
            return (await make_plan(self.bot, guild)).texts(tidy)
        numbered = "\n".join(f"{i}. {a.text}" for i, a in enumerate(plan.actions, 1)) or "Nothing new to add."
        extra = ""
        if plan.optional:
            extra = ("\n\n**Tidy up**, only if you press that button. It moves things that were already here. "
                     "Their messages and permissions stay the same:\n" + "\n".join("- " + a.text for a in plan.optional))
        view = confirm.Ask(self.bot.owner_id, plan.actions, optional=plan.optional, recheck=recheck, on_start=start,
                           finished="All set. Have a look around, and use `/help` to see what else I can do.")
        await confirm.say(interaction, f"Here's what I'd do in **{guild.name}** ({guild.member_count} members). "
                                       f"Nothing happens until you press a button.\n\n{numbered}{extra}{told}", view)


async def setup(bot):
    await bot.add_cog(Setup(bot))
