"""Everything the bot can change, as actions that can be shown first and run after.

Slash commands, /setup and /ask all go through here, so they share the same limits.
"""
import re
from dataclasses import dataclass
from typing import Awaitable, Callable

import discord

# What the bot asks for when it's invited. Not Administrator.
PERMS = discord.Permissions(
    view_channel=True, send_messages=True, embed_links=True, read_message_history=True,
    manage_channels=True, manage_roles=True, manage_guild=True,
    # Discord only lets a bot hand out or block permissions that it has itself.
    manage_messages=True, manage_threads=True, moderate_members=True,
    create_public_threads=True, create_private_threads=True, send_messages_in_threads=True,
)
READ_ONLY = dict(send_messages=False, create_public_threads=False,
                 create_private_threads=False, send_messages_in_threads=False)


class Problem(Exception):
    """Something to tell the owner in plain words."""


@dataclass
class Action:
    text: str
    run: Callable[[], Awaitable[None]]
    deletes: bool = False


def norm(name):
    return re.sub(r"[^a-z0-9]", "", name.lower())


def kind_of(channel):
    if isinstance(channel, discord.ForumChannel):
        return "forum"
    if isinstance(channel, discord.VoiceChannel):
        return "voice"
    if isinstance(channel, discord.TextChannel):
        return "announcement" if channel.is_news() else "text"
    return "category" if isinstance(channel, discord.CategoryChannel) else "other"


def quote(text, limit=1500):
    text = text if len(text) <= limit else text[:limit] + " ..."
    return "\n".join("> " + line for line in text.splitlines()) or "> (empty)"


def locked(guild):
    """Everyone can read, only the owner and this bot can post. (The owner always can.)"""
    out = {guild.default_role: discord.PermissionOverwrite(**READ_ONLY)}
    out[guild.self_role or guild.me] = discord.PermissionOverwrite(view_channel=True, send_messages=True)
    return out


def check_name(name):
    name = (name or "").strip().lstrip("#").strip()
    if not 1 <= len(name) <= 100:
        raise Problem("A name has to be 1 to 100 characters.")
    return name


def add_section(guild, name, after=None):
    name = check_name(name)

    async def run():
        made = await guild.create_category(name, reason="asked for by the server owner")
        if after:
            after(made)

    return Action(f"Add section **{name}**", run)


def rename_section(category, name, after=None):
    name = check_name(name)

    async def run():
        await category.edit(name=name, reason="asked for by the server owner")
        if after:
            after(category)

    return Action(f"Rename the section **{category.name}** to **{name}**", run)


def move_channel(channel, under, find_category, after=None):
    """Only changes which section it's in. Messages and permissions stay as they are."""
    async def run():
        await channel.edit(category=await find_category(), reason="asked for by the server owner")
        if after:
            after(channel)

    return Action(f"Move **{shown(channel)}** into **{under}**", run)


def shown(channel):
    return channel.name if kind_of(channel) in ("voice", "category") else f"#{channel.name}"


def add_channel(guild, name, kind="text", topic="", only_owner_posts=False, category=None, tags=(), after=None,
                under=None, find_category=None):
    """`under` and `find_category` are for a section that only gets made earlier in the same plan."""
    name = check_name(name)
    if kind in ("forum", "announcement") and "COMMUNITY" not in guild.features:
        raise Problem(f"A {kind} channel needs Community turned on in Server Settings.")
    if len(topic) > (4096 if kind == "forum" else 1024):
        raise Problem("That topic is too long.")
    if kind == "voice" and only_owner_posts:
        raise Problem("Only-you posting doesn't work for voice channels.")

    async def run():
        extra = {"category": await find_category() if find_category else category, "reason": "asked for by the server owner"}
        if only_owner_posts:
            extra["overwrites"] = locked(guild)
        if kind == "voice":
            made = await guild.create_voice_channel(name, **extra)
        elif kind == "forum":
            made = await guild.create_forum(name, topic=topic, available_tags=[
                discord.ForumTag(name=t["name"], moderated=t.get("mods_only", False)) for t in tags], **extra)
        else:
            made = await guild.create_text_channel(name, topic=topic, news=kind == "announcement", **extra)
        if after:
            after(made)

    label = {"text": "channel", "announcement": "announcement channel"}.get(kind, f"{kind} channel")
    bits = [f"Add {label} **#{name}**" if kind != "voice" else f"Add voice channel **{name}**"]
    if only_owner_posts:
        bits.append("only you and I can post")
    if under or category:
        bits.append(f"in {under or category.name}")
    if tags:
        bits.append("tags: " + ", ".join(t["name"] for t in tags))
    text = ", ".join(bits)
    if topic and kind != "voice":
        text += (", with this posting guide:\n" if kind == "forum" else ", with this topic:\n") + quote(topic, 4096)
    return Action(text, run)


def edit_channel(channel, new_name=None, topic=None, slowmode=None, only_owner_posts=None, add_tags=(), after=None):
    kind, changes, said = kind_of(channel), {}, []
    if new_name is not None and check_name(new_name) != channel.name:
        changes["name"] = check_name(new_name)
        said.append(f"rename it to **#{changes['name']}**")
    if topic is not None:
        if kind == "voice":
            raise Problem("Voice channels don't have a topic.")
        if len(topic) > (4096 if kind == "forum" else 1024):
            raise Problem("That topic is too long.")
        if topic != (channel.topic or ""):
            changes["topic"] = topic
            said.append(f"change the topic from\n{quote(channel.topic or '')}\nto\n{quote(topic)}\n")
    if slowmode is not None:
        if not 0 <= slowmode <= 21600:
            raise Problem("Slowmode goes from 0 to 21600 seconds.")
        changes["slowmode_delay"] = slowmode
        said.append(f"set slowmode to {slowmode} seconds")
    have = {t.name.lower() for t in getattr(channel, "available_tags", [])}
    new_tags = [t for t in add_tags if t["name"].lower() not in have]
    if new_tags:
        said.append("add tags: " + ", ".join(t["name"] for t in new_tags))
    if only_owner_posts is not None:
        if kind == "voice":
            raise Problem("Only-you posting doesn't work for voice channels.")
        said.append("let only you and me post" if only_owner_posts else "let everyone post")
    if not said:
        return None

    async def run():
        edits = dict(changes)
        if new_tags:
            edits["available_tags"] = list(channel.available_tags) + [
                discord.ForumTag(name=t["name"], moderated=t.get("mods_only", False)) for t in new_tags]
        if edits:
            await channel.edit(**edits, reason="asked for by the server owner")
        if only_owner_posts is not None:
            guild = channel.guild
            me = guild.self_role or guild.me
            mine = channel.overwrites_for(me)
            mine.update(view_channel=True, send_messages=True)
            everyone = channel.overwrites_for(guild.default_role)
            everyone.update(**{k: (False if only_owner_posts else None) for k in READ_ONLY})
            if only_owner_posts:  # let the bot in before shutting everyone else out
                await channel.set_permissions(me, overwrite=mine)
            await channel.set_permissions(guild.default_role, overwrite=everyone)
        if after:
            after(channel)

    return Action(f"In **#{channel.name}**: " + "; ".join(said), run)


def delete_channel(channel, after=None):
    guild = channel.guild
    if channel in (guild.rules_channel, guild.public_updates_channel):
        raise Problem(f"Discord needs #{channel.name} while Community is on, so it can't be deleted.")
    if isinstance(channel, discord.CategoryChannel):
        if channel.channels:
            raise Problem("That section still has channels in it, so I won't delete it.")
        what = f"the empty section **{channel.name}**"
    else:
        what = f"**{shown(channel)}**" + ("" if kind_of(channel) == "voice" else " and every message in it")

    async def run():
        await channel.delete(reason="asked for by the server owner")
        if after:
            after(channel)

    return Action(f"Delete {what}, for good", run, deletes=True)


def add_role(guild, name, permissions=(), mentionable=False, after=None, color=None, give_to=()):
    """`give_to` can hold "owner" and "bot"."""
    name = check_name(name)
    if any(norm(r.name) == norm(name) for r in guild.roles):
        raise Problem(f"There's already a role called {name}.")
    allowed = ("manage_messages", "manage_threads", "moderate_members")
    if set(permissions) - set(allowed):
        raise Problem("I only hand out: " + ", ".join(allowed))

    async def run():
        made = await guild.create_role(
            name=name, mentionable=mentionable, permissions=discord.Permissions(**{p: True for p in permissions}),
            colour=discord.Colour.from_str(color) if color else discord.Colour.default(), reason="asked for by the server owner")
        if "owner" in give_to:
            await (await guild.fetch_member(guild.owner_id)).add_roles(made, reason="asked for by the server owner")
        if "bot" in give_to:
            await guild.me.add_roles(made, reason="asked for by the server owner")
        if after:
            after(made)

    can = {"manage_messages": "delete messages", "manage_threads": "manage threads", "moderate_members": "time people out"}
    text = f"Add role **{name}**" + (f" with the color {color}" if color else "")
    if permissions:
        text += " (can " + ", ".join(can[p] for p in permissions) + ")"
    who = " and ".join({"owner": "you", "bot": "me"}[g] for g in give_to)
    return Action(text + (f". It has no powers, and I'd give it to {who}" if who and not permissions else
                          f". I'd give it to {who}" if who else ". Nobody gets it until you give it to them"), run)


def color_role(role, color, after=None):
    if role >= role.guild.me.top_role:
        raise Problem(f"The role {role.name} is above mine, so I can't change it.")

    async def run():
        await role.edit(colour=discord.Colour.from_str(color), reason="asked for by the server owner")
        if after:
            after(role)

    return Action(f"Give the role **{role.name}** the color {color}", run)


def delete_role(role):
    if role.is_default() or role.managed:
        raise Problem("That role belongs to Discord or to a bot, so I can't delete it.")
    if role >= role.guild.me.top_role:
        raise Problem("That role is above mine, so I can't delete it.")

    async def run():
        await role.delete(reason="asked for by the server owner")

    return Action(f"Delete the role **{role.name}** and take it off everyone who has it", run, deletes=True)


def post(channel, text, mentions=False, after=None):
    text = (text or "").strip()
    if not 1 <= len(text) <= 2000:
        raise Problem("A message has to be 1 to 2000 characters.")
    if kind_of(channel) not in ("text", "announcement"):
        raise Problem("I can only post in text and announcement channels.")
    allowed = discord.AllowedMentions(everyone=False, users=mentions, roles=mentions)

    async def run():
        if not channel.permissions_for(channel.guild.me).send_messages:
            me = channel.guild.self_role or channel.guild.me
            mine = channel.overwrites_for(me)
            mine.update(view_channel=True, send_messages=True)
            await channel.set_permissions(me, overwrite=mine)
        sent = await channel.send(text, allowed_mentions=allowed)
        if after:
            after(sent)

    first = "" if channel.permissions_for(channel.guild.me).send_messages else " (I'll give myself permission to post there first)"
    return Action(f"Post in **#{channel.name}**{first}:\n{quote(text, 2000)}", run)


def edit_message(message, text, what, after=None, fill=lambda text: text):
    """`fill` turns the shown text into what gets sent, at the last moment."""
    text = (text or "").strip()
    if not 1 <= len(text) <= 2000:
        raise Problem("A message has to be 1 to 2000 characters.")

    async def run():
        await message.edit(content=fill(text), allowed_mentions=discord.AllowedMentions.none())
        if after:
            after(text)

    return Action(f"Change {what} to:\n{quote(text, 2000)}", run)


def why(error):
    """Discord's reason, in words the owner can use."""
    if isinstance(error, Problem):
        return str(error)
    if isinstance(error, discord.Forbidden):
        return f"Discord said I'm not allowed to ({error.text or 'missing permission'})."
    if isinstance(error, discord.HTTPException):
        return f"Discord said no: {error.text or error.status}"
    return f"Something broke on my side ({type(error).__name__}). The log on the mini PC has the details."
