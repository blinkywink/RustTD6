"""/setup: compare layout.json with the server and add what's missing."""
import re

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


async def make_plan(bot, guild):
    """Returns (actions, notes, remember). Nothing is changed here."""
    want, state = store.layout(), bot.state
    known = state.setdefault("channels", {})
    actions, notes, adopt = [], [], {}
    channels = [c for c in await guild.fetch_channels() if not isinstance(c, discord.CategoryChannel)]
    # fetch_channels gives fresh copies; use the cached twin when there is one, so later edits stay in sync
    channels = [guild.get_channel(c.id) or c for c in channels]
    by_id = {c.id: c for c in channels}

    def find(entry):
        wanted_voice = entry["kind"] == "voice"
        same = [c for c in channels if ops.norm(c.name) == ops.norm(entry["name"])
                and (ops.kind_of(c) == "voice") == wanted_voice]
        if entry["key"] == "rules" and guild.rules_channel and guild.rules_channel.id in by_id and not same:
            if "rule" in guild.rules_channel.name.lower():
                return by_id[guild.rules_channel.id]
        return same[0] if same else None

    def parent_for(entry):
        beside = next((e for e in want["channels"] if e["key"] == entry.get("next_to")), None)
        if not beside:
            return None
        saved = by_id.get(known.get(beside["key"], {}).get("id")) or find(beside)
        category = saved.category if saved else None
        if category and category.permissions_for(guild.default_role).view_channel:
            return category
        return None

    def remember(entry, channel_id):
        known[entry["key"]] = {"id": channel_id, "name": entry["name"], "topic": entry.get("topic", ""),
                               "tags": [t["name"] for t in entry.get("tags", [])]}
        state.save()

    for entry in want["channels"]:
        saved = known.get(entry["key"])
        if saved and saved["id"] not in by_id:
            notes.append(f"**#{entry['name']}** was deleted or hidden from me, so I'm leaving it out.")
            continue
        if saved:
            channel = by_id[saved["id"]]
            had = saved.get("tags", [])
            change = ops.edit_channel(
                channel,
                new_name=entry["name"] if entry["name"] != saved["name"] else None,
                topic=entry.get("topic", "") if entry.get("topic", "") != saved["topic"] else None,
                add_tags=[t for t in entry.get("tags", []) if t["name"] not in had],
                after=lambda c, e=entry: remember(e, c.id))
            if change:
                actions.append(change)
            continue
        channel = find(entry)
        if channel:
            adopt[entry["key"]] = (entry, channel.id)
            kind = ops.kind_of(channel)
            odd = f" (it's a {kind} channel, I'd have made it a {entry['kind']} one)" if kind != entry["kind"] else ""
            notes.append(f"**#{channel.name}** is already there{odd}, so I'm keeping it.")
            continue
        if guild.rules_channel is None and "COMMUNITY" in guild.features and entry["key"] == "rules":
            notes.append("I can't see your rules channel, so I'm not making a second one. Let my role see it.")
            continue
        actions.append(ops.add_channel(
            guild, entry["name"], entry["kind"], entry.get("topic", ""), entry.get("only_owner_posts", False),
            parent_for(entry), entry.get("tags", ()), after=lambda c, e=entry: remember(e, c.id)))

    # The rules message goes in once every channel it links to exists.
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

    done = state.setdefault("made", [])
    for role in want.get("roles", []):
        if role["key"] in done:
            continue
        if any(ops.norm(r.name) == ops.norm(role["name"]) for r in guild.roles):
            notes.append(f"There's already a **{role['name']}** role, so I won't touch it.")
            continue

        def made(_role, key=role["key"]):
            done.append(key)
            state.save()
        actions.append(ops.add_role(guild, role["name"], role.get("permissions", ()), after=made))

    actions += await automod_actions(guild, want.get("automod", {}), done, state, notes)

    def adopt_all():
        for entry, channel_id in adopt.values():
            remember(entry, channel_id)

    return actions, notes, adopt_all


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

    shown = text.replace("{#", "#").replace("}", "")
    first = ""
    if channel and not channel.permissions_for(guild.me).send_messages:
        first = " (I'll give myself permission to post there first)"
    return ops.Action(f"Post these rules in **#{channel.name if channel else 'rules'}**{first}:\n{ops.quote(shown, 2000)}", run)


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
    return ops.edit_message(message, fill_in(text, bot.state["channels"]), "the rules", after=after)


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
        for saved in self.bot.state.get("channels", {}).values():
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

        actions, notes, adopt = await make_plan(self.bot, guild)
        told = "\n\nLeaving alone:\n" + "\n".join("- " + n for n in notes) if notes else ""

        def start():  # from here on this is the server I look after
            self.bot.state["guild_id"] = guild.id
            self.bot.allowed = {guild.id}
            adopt()
            self.bot.state.save()

        if not actions:
            start()
            return await confirm.say(interaction, f"**{guild.name}** already matches the plan. Nothing to do." + told)

        async def recheck():
            return (await make_plan(self.bot, guild))[0]
        numbered = "\n".join(f"{i}. {a.text}" for i, a in enumerate(actions, 1))
        view = confirm.Ask(self.bot.owner_id, actions, recheck=recheck, on_start=start,
                           finished="All set. Have a look around, and use `/help` to see what else I can do.")
        await confirm.say(interaction, f"Here's what I'd do in **{guild.name}** ({guild.member_count} members). "
                                       f"Nothing happens until you press the button.\n\n{numbered}{told}", view)


async def setup(bot):
    await bot.add_cog(Setup(bot))
