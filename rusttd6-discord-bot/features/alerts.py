"""Posts about new RustTD6 versions and, if turned on, new YouTube videos.

It checks the public GitHub and YouTube pages itself, so there's no webhook address to keep secret.
"""
import asyncio
import logging
import re
import xml.etree.ElementTree as ET
from typing import Literal, Optional

import aiohttp
import discord
from discord import app_commands
from discord.ext import commands, tasks

import confirm
import ops
import store

log = logging.getLogger("bot")
GITHUB = "https://api.github.com/repos/{}/releases?per_page=20"
YOUTUBE = "https://www.youtube.com/feeds/videos.xml?channel_id={}"
YT = "{http://www.youtube.com/xml/schemas/2015}"
ATOM = "{http://www.w3.org/2005/Atom}"


def new_releases(releases, tag_shape, seen):
    """Oldest first. Skips drafts and the repo's data and runtime uploads, which aren't game versions."""
    fresh = [r for r in releases if not r.get("draft") and re.search(tag_shape, r["tag_name"]) and r["tag_name"] not in seen]
    return sorted(fresh, key=lambda r: r.get("published_at") or "")


def release_text(repo, release):
    name = release.get("name") or release["tag_name"]
    early = " (early test version)" if release.get("prerelease") else ""
    return f"**RustTD6 {name}** is out{early}\nhttps://github.com/{repo}/releases/tag/{release['tag_name']}"


def videos(feed):
    out = []
    for entry in ET.fromstring(feed).findall(ATOM + "entry"):
        out.append((entry.findtext(YT + "videoId"), entry.findtext(ATOM + "title") or "New video"))
    return [v for v in out if v[0]]


class Alerts(commands.Cog):
    def __init__(self, bot):
        self.bot = bot
        self.http = None
        self.etag = None

    async def cog_load(self):
        self.http = aiohttp.ClientSession(timeout=aiohttp.ClientTimeout(total=30),
                                          headers={"User-Agent": "rusttd6-discord-bot"}, trust_env=True)
        self.check.start()

    async def cog_unload(self):
        self.check.cancel()
        await self.http.close()

    @tasks.loop(minutes=10)
    async def check(self):
        guild = self.bot.guild()
        if not guild:
            return
        for job in (self.check_github, self.check_youtube):
            try:
                await job(guild)
            except (aiohttp.ClientError, asyncio.TimeoutError, discord.HTTPException, ops.Problem, ET.ParseError) as error:
                log.warning("%s failed, trying again in 10 minutes: %s", job.__name__, type(error).__name__ + f" {getattr(error, 'status', '')}")
            except Exception:  # a bad answer must not stop the loop for good
                log.exception("%s failed", job.__name__)

    @check.before_loop
    async def wait(self):
        await self.bot.wait_until_ready()

    async def check_github(self, guild):
        state, repo = self.bot.state, self.bot.config["github_repo"]
        on = state.setdefault("github", {"on": True, "seen": None})
        channel = guild.get_channel(on.get("channel") or state.get("channels", {}).get("releases", {}).get("id") or 0)
        if not on["on"] or not channel:
            return
        headers = {"Accept": "application/vnd.github+json"}
        if self.etag:
            headers["If-None-Match"] = self.etag
        async with self.http.get(GITHUB.format(repo), headers=headers) as answer:
            if answer.status == 304:
                return
            answer.raise_for_status()
            etag, found = answer.headers.get("ETag"), await answer.json()
        first = on["seen"] is None
        for release in new_releases(found, self.bot.config["release_tags"], on["seen"] or []):
            if not first:  # the first look only notes what's already out
                await ops.post(channel, release_text(repo, release)).run()
            on["seen"] = (on["seen"] or []) + [release["tag_name"]]
            state.save()
        if first:
            on["seen"] = on["seen"] or []
            state.save()
        self.etag = etag  # only once everything is posted, so a failed post is tried again

    async def check_youtube(self, guild):
        on = self.bot.state.get("youtube")
        channel = guild.get_channel(on["channel"]) if on else None
        if not channel:
            return
        async with self.http.get(YOUTUBE.format(on["id"])) as answer:
            answer.raise_for_status()
            found = videos(await answer.text())
        first = on["seen"] is None
        for video, title in reversed(found):  # the feed is newest first
            if video in (on["seen"] or []):
                continue
            if not first:
                await ops.post(channel, f"New video: **{discord.utils.escape_markdown(title)}**\nhttps://www.youtube.com/watch?v={video}").run()
            on["seen"] = ((on["seen"] or []) + [video])[-200:]
            self.bot.state.save()
        if first:
            on["seen"] = on["seen"] or []
            self.bot.state.save()

    @app_commands.command(description="Turn posts about new versions or new YouTube videos on or off")
    @app_commands.describe(post_in="Where to post", youtube_id="Your YouTube channel ID. It starts with UC.")
    async def alerts(self, interaction: discord.Interaction, what: Literal["new versions", "youtube videos"],
                     turn: Literal["on", "off"], post_in: Optional[discord.TextChannel] = None, youtube_id: Optional[str] = None):
        state = self.bot.state
        if what == "new versions":
            saved = state.setdefault("github", {"on": True, "seen": None})
            if turn == "on" and not saved["on"]:
                saved["seen"] = None  # don't post everything that came out while it was off
            saved["on"] = turn == "on"
            if post_in:
                saved["channel"] = post_in.id
            target = post_in or interaction.guild.get_channel(saved.get("channel") or state.get("channels", {}).get("releases", {}).get("id") or 0)
            if turn == "on" and not target:
                raise ops.Problem("Tell me where to post with `post_in`, or run `/setup` first.")
        elif turn == "off":
            state.pop("youtube", None)
        else:
            old = state.get("youtube") or {}
            channel_id = (youtube_id or old.get("id") or "").strip()
            if not re.fullmatch(r"UC[\w-]{22}", channel_id):
                raise ops.Problem("I need your YouTube channel ID. It starts with UC and is 24 characters long. "
                                  "YouTube shows it under Settings, Advanced settings.")
            target = post_in or interaction.guild.get_channel(old.get("channel") or 0)
            if not target:
                raise ops.Problem("Tell me where to post with `post_in`.")
            state["youtube"] = {"id": channel_id, "channel": target.id,
                                "seen": old.get("seen") if old.get("id") == channel_id else None}
        state.save()
        where = f" They go in {target.mention}, and I check every 10 minutes." if turn == "on" else ""
        await confirm.say(interaction, f"Posts about {what} are {turn}.{where}")
        if turn == "on":
            self.etag = None
            self.check.restart()


async def setup(bot):
    await bot.add_cog(Alerts(bot))
