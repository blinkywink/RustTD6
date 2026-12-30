"""Slash commands to add, change and delete things, and to post as the bot."""
from typing import Literal, Optional

import discord
from discord import app_commands
from discord.ext import commands

import confirm
import ops
from features import setup as setup_feature

Kind = Literal["text", "forum", "announcement", "voice"]
Who = Literal["everyone", "only me"]
AnyChannel = discord.abc.GuildChannel

HELP = """**What I can do** (only you can use these)
`/setup` adds whatever is in the plan and missing here. It shows you the plan first.
`/channel add`, `/channel edit`, `/channel delete`
`/role add`, `/role delete`
`/rules` changes the rules message
`/post` posts something as me
`/alerts` turns posts about new versions or new YouTube videos on and off
`/ask` takes plain words like "add a clips channel", if you've added a paid AI key
To change one of my posts: right-click it (hold it on a phone), then **Apps**, **Edit this post**.

I always ask before I delete anything."""


class LongText(discord.ui.Modal):
    def __init__(self, title, label, on_text, text=""):
        super().__init__(title=title)
        self.on_text = on_text
        self.box = discord.ui.TextInput(label=label, style=discord.TextStyle.paragraph, default=text or None, max_length=2000)
        self.add_item(self.box)

    async def on_submit(self, interaction):
        await interaction.response.defer(ephemeral=True, thinking=True)
        try:
            action = await self.on_text(self.box.value)
        except ops.Problem as error:
            return await confirm.say(interaction, str(error))
        await confirm.run_all(interaction, [action])


@app_commands.guild_only()
@app_commands.default_permissions(administrator=True)
class ChannelGroup(commands.GroupCog, group_name="channel", group_description="Add, change or delete a channel"):
    def __init__(self, bot):
        self.bot = bot

    @app_commands.command(description="Add a channel")
    @app_commands.describe(topic="Shown at the top. In a forum it's the posting guide.", tags="Forum tags, with commas between them")
    async def add(self, interaction: discord.Interaction, name: str, kind: Kind = "text", topic: str = "",
                  who_can_post: Who = "everyone", category: Optional[discord.CategoryChannel] = None, tags: str = ""):
        labels = [{"name": t.strip()[:20]} for t in tags.split(",") if t.strip()][:20]
        if labels and kind != "forum":
            raise ops.Problem("Only forums have tags.")
        action = ops.add_channel(interaction.guild, name, kind, topic, who_can_post == "only me", category, labels)
        await interaction.response.defer(ephemeral=True, thinking=True)
        await confirm.run_all(interaction, [action])

    @app_commands.command(description="Rename a channel, or change its topic, slowmode or who can post")
    @app_commands.describe(slowmode="Seconds between messages, 0 to turn it off", add_tag="A new tag, for forums")
    async def edit(self, interaction: discord.Interaction, channel: AnyChannel, new_name: Optional[str] = None,
                   topic: Optional[str] = None, slowmode: Optional[app_commands.Range[int, 0, 21600]] = None,
                   who_can_post: Optional[Who] = None, add_tag: Optional[str] = None):
        if ops.kind_of(channel) in ("category", "other"):
            raise ops.Problem("I can change text, announcement, forum and voice channels.")
        if add_tag and ops.kind_of(channel) != "forum":
            raise ops.Problem("Only forums have tags.")
        action = ops.edit_channel(channel, new_name, topic, slowmode,
                                  None if who_can_post is None else who_can_post == "only me",
                                  [{"name": add_tag.strip()[:20]}] if add_tag and add_tag.strip() else ())
        if not action:
            raise ops.Problem("That's how it already is, so there's nothing to change.")
        await interaction.response.defer(ephemeral=True, thinking=True)
        await confirm.run_all(interaction, [action])

    @app_commands.command(description="Delete a channel. Asks you first.")
    async def delete(self, interaction: discord.Interaction, channel: AnyChannel):
        await confirm.ask(interaction, self.bot, "This can't be undone:", [ops.delete_channel(channel)])


@app_commands.guild_only()
@app_commands.default_permissions(administrator=True)
class RoleGroup(commands.GroupCog, group_name="role", group_description="Add or delete a role"):
    def __init__(self, bot):
        self.bot = bot

    @app_commands.command(description="Add a role")
    @app_commands.describe(can_be_tagged="Whether everyone can tag it with @")
    async def add(self, interaction: discord.Interaction, name: str, can_be_tagged: bool = False):
        action = ops.add_role(interaction.guild, name, mentionable=can_be_tagged)
        await interaction.response.defer(ephemeral=True, thinking=True)
        await confirm.run_all(interaction, [action])

    @app_commands.command(description="Delete a role. Asks you first.")
    async def delete(self, interaction: discord.Interaction, role: discord.Role):
        await confirm.ask(interaction, self.bot, "This can't be undone:", [ops.delete_role(role)])


class Manage(commands.Cog):
    def __init__(self, bot):
        self.bot = bot
        self.menu = app_commands.ContextMenu(name="Edit this post", callback=self.edit_post)
        self.menu.default_permissions = discord.Permissions(administrator=True)
        bot.tree.add_command(self.menu)

    async def cog_unload(self):
        self.bot.tree.remove_command(self.menu.name, type=self.menu.type)

    @app_commands.command(description="What I can do")
    async def help(self, interaction: discord.Interaction):
        await confirm.say(interaction, HELP)

    @app_commands.command(description="Post something as the bot")
    async def post(self, interaction: discord.Interaction, channel: discord.TextChannel):
        async def on_text(text):
            return ops.post(channel, text, mentions=True)
        await interaction.response.send_modal(LongText(f"Post in #{channel.name}"[:45], "Your message", on_text))

    @app_commands.command(description="Change the rules")
    async def rules(self, interaction: discord.Interaction):
        bot, guild = self.bot, interaction.guild
        message = await setup_feature.rules_message(bot, guild)
        if message:
            async def on_text(text):
                return ops.edit_message(message, text, "the rules")
            return await interaction.response.send_modal(LongText("Rules", "The whole rules message", on_text, message.content))
        saved = bot.state.get("channels", {}).get("rules", {}).get("id")
        channel = guild.get_channel(saved or 0) or guild.rules_channel
        if not channel:
            raise ops.Problem("I don't know which channel the rules go in. Run `/setup` first.")
        layout = setup_feature.store.layout()["rules_text"]

        async def on_text(text):
            def after(sent):
                bot.state.update(rules_text=layout, rules_message={"channel": sent.channel.id, "id": sent.id})
                bot.state.save()
            return ops.post(channel, text, after=after)
        text = setup_feature.fill_in(layout, bot.state.get("channels", {}))
        await interaction.response.send_modal(LongText("Rules", f"Goes in #{channel.name}"[:45], on_text, text))

    async def edit_post(self, interaction: discord.Interaction, message: discord.Message):
        if message.author.id != self.bot.user.id:
            raise ops.Problem("I can only edit my own posts.")

        async def on_text(text):
            return ops.edit_message(message, text, "that post")
        await interaction.response.send_modal(LongText("Edit this post", "The whole message", on_text, message.content))


async def setup(bot):
    await bot.add_cog(ChannelGroup(bot))
    await bot.add_cog(RoleGroup(bot))
    await bot.add_cog(Manage(bot))
