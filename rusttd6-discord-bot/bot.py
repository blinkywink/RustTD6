"""RustTD6 Discord bot.

python bot.py            run it
python bot.py set-token  paste the bot token (hidden) and check it. With a "-" after it, reads it from standard input.
python bot.py set-ai-key paste an Anthropic API key (hidden), only if you want /ask
python bot.py invite     show the link that adds the bot to a server
"""
import asyncio
import getpass
import logging
import re
import sys
import warnings

import discord
from discord import app_commands
from discord.ext import commands

import confirm
import ops
import store

log = logging.getLogger("bot")
FEATURES = ("features.setup", "features.manage", "features.alerts", "features.ask")
STOP_FOR_GOOD = 78  # the service doesn't restart on this one


def link_for(app_id, guild_id=None):
    guild = discord.Object(int(guild_id)) if guild_id else discord.utils.MISSING
    return discord.utils.oauth_url(app_id, permissions=ops.PERMS, guild=guild, scopes=("bot", "applications.commands"))


class OwnerTree(app_commands.CommandTree):
    """Every command goes through here first, so nobody but the owner gets past."""

    async def interaction_check(self, interaction):
        bot = interaction.client
        if interaction.user.id != bot.owner_id:
            await interaction.response.send_message("Only the server owner can use me.", ephemeral=True)
            return False
        if interaction.guild_id not in bot.allowed:
            await interaction.response.send_message("I'm not set up for this server.", ephemeral=True)
            return False
        return True

    async def on_error(self, interaction, error):
        error = getattr(error, "original", error)
        if not isinstance(error, (ops.Problem, discord.HTTPException)):
            log.error("a command failed", exc_info=error)
        try:
            await confirm.say(interaction, ops.why(error))
        except discord.HTTPException:
            log.warning("couldn't tell the owner about it")


class Bot(commands.Bot):
    def __init__(self):
        # Only basic server info. The bot can't read what members write.
        super().__init__(command_prefix=commands.when_mentioned, help_command=None, tree_cls=OwnerTree,
                         intents=discord.Intents(guilds=True), allowed_mentions=discord.AllowedMentions.none())
        self.config, self.state = store.config(), store.State.load()
        self.allowed = set()

    async def on_message(self, message):
        pass  # no text commands

    def invite_link(self):
        return link_for(self.application_id or self.user.id, self.config["guild_id"])

    def guild(self):
        """The one server this bot looks after, once /setup has run there."""
        return self.get_guild(self.state.get("guild_id") or 0) if self.state.get("guild_id") in self.allowed else None

    async def setup_hook(self):
        app = await self.application_info()
        owner = app.team.owner_id if app.team else app.owner.id
        self.owner_id = int(self.config["owner_id"] or owner)
        for name in FEATURES:
            await self.load_extension(name)
        for command in self.tree.get_commands():
            command.guild_only = True
            command.default_permissions = discord.Permissions(administrator=True)

    async def on_ready(self):
        log.info("signed in as %s", self.user)
        for guild in self.guilds:
            await self.meet(guild)
        if not self.allowed:
            log.warning("I'm not in your server yet. Add me with this link: %s", self.invite_link())

    async def on_guild_join(self, guild):
        await self.meet(guild)

    async def meet(self, guild):
        """Show commands only in the owner's own server, or the one in config.json or already set up."""
        chosen = self.config["guild_id"] or self.state.get("guild_id")
        if guild.owner_id != self.owner_id or (chosen and int(chosen) != guild.id):
            log.warning("ignoring the server %s (%s): it isn't the one in config.json, or its owner isn't owner_id",
                        guild.name, guild.id)
            return
        if guild.id in self.allowed:  # just a reconnect
            return
        self.allowed.add(guild.id)
        self.tree.copy_global_to(guild=guild)
        await self.tree.sync(guild=guild)
        log.info("ready in %s (%s). Type /setup there.", guild.name, guild.id)


def hidden(prompt):
    """Read a secret without showing it. Refuses to go on if the screen would show it."""
    with warnings.catch_warnings():
        warnings.simplefilter("error", getpass.GetPassWarning)
        try:
            return getpass.getpass(prompt).strip().strip("\"'")
        except getpass.GetPassWarning:
            sys.exit("I can't hide what you type here. Run this in a normal terminal window.")


async def try_token(token):
    client = discord.Client(intents=discord.Intents.none())
    async with client:
        await client.login(token)
        app = await client.application_info()
        expected = store.config().get("application_id")
        if expected and int(expected) != app.id:
            sys.exit(f"That token belongs to a different bot ({app.name}), so I didn't save it. Copy the one from your RustTD6 bot.")
        return app.name, link_for(app.id, store.config().get("guild_id"))


def set_token(from_stdin=False):
    if from_stdin:
        token = sys.stdin.readline().strip().strip("\"'")
    else:
        print("Paste the bot token and press Enter. Nothing shows while you paste, that's normal.")
        token = hidden("Token: ")
    if not store.TOKEN_SHAPE.fullmatch(token):
        sys.exit("That doesn't look like a bot token. It's the long text under Bot > Reset Token, in three parts with dots.")
    try:
        name, link = asyncio.run(try_token(token))
    except discord.LoginFailure:
        sys.exit("Discord says that token is wrong or was reset. Get a new one with Reset Token and try again.")
    except (discord.HTTPException, OSError):
        sys.exit("I couldn't reach Discord, so I didn't save anything. Try again in a minute.")
    store.save_secret("token", token)
    print(f"Saved. It belongs to {name}.\n\nAdd the bot to your server with this link:\n{link}")


def set_ai_key():
    print("This turns on /ask, which costs money each time you use it. Nothing shows while you paste.")
    key = hidden("Anthropic API key (leave empty to turn it off): ")
    if not key:
        (store.DATA / "ai_key").unlink(missing_ok=True)
        print("/ask is off.")
    elif re.fullmatch(r"sk-ant-[\w-]{20,}", key):
        store.save_secret("ai_key", key)
        print("Saved. /ask is on.")
    else:
        sys.exit("That doesn't look like an Anthropic API key, so I didn't save it.")


def main():
    what = sys.argv[1] if len(sys.argv) > 1 else "run"
    if what == "set-token":
        return set_token(from_stdin=sys.argv[2:] == ["-"])
    if what == "set-ai-key":
        return set_ai_key()
    if what == "invite" and store.config().get("application_id"):
        return print(link_for(store.config()["application_id"], store.config().get("guild_id")))
    token = store.secret("token")
    if not token:
        print("There's no bot token yet. Run set-token first.", file=sys.stderr)
        sys.exit(STOP_FOR_GOOD)
    if what == "invite":
        return print(asyncio.run(try_token(token))[1])
    if what != "run":
        sys.exit(__doc__)
    store.layout()  # stop now if the file is broken, not halfway through a /setup
    try:
        Bot().run(token, log_level=logging.INFO)
    except discord.LoginFailure:
        print("Discord refused the token. Run set-token with a new one.", file=sys.stderr)
        sys.exit(STOP_FOR_GOOD)


if __name__ == "__main__":
    main()
