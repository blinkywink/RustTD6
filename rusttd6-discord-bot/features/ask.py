"""/ask: plain words. Off until the owner adds a paid Anthropic API key.

The model only fills in a form. The bot turns the form into the same actions as the slash commands, shows
them, and waits for the button. What gets sent: the request, channel names and topics, role names and the
rules text. Never anyone's messages.
"""
import json
import logging

import discord
from discord import app_commands
from discord.ext import commands

import confirm
import ops
import store
from features import setup as setup_feature

log = logging.getLogger("bot")
TEXT = {"type": ["string", "null"]}
FORM = {
    "type": "object",
    "additionalProperties": False,
    "required": ["reply", "actions"],
    "properties": {
        "reply": {"type": "string", "description": "One short, casual sentence for the owner."},
        "actions": {"type": "array", "items": {
            "type": "object",
            "additionalProperties": False,
            "required": ["do", "name", "new_name", "kind", "text", "slowmode", "who_can_post", "category", "tags"],
            "properties": {
                "do": {"type": "string", "enum": ["add_channel", "edit_channel", "delete_channel", "add_role",
                                                  "delete_role", "post", "change_rules"]},
                "name": {**TEXT, "description": "The channel or role this is about, exactly as listed if it exists."},
                "new_name": {**TEXT, "description": "edit_channel only: the new name."},
                "kind": {"type": ["string", "null"], "enum": ["text", "forum", "announcement", "voice", None]},
                "text": {**TEXT, "description": "Topic for channels, the message for post, the whole new rules for change_rules."},
                "slowmode": {"type": ["integer", "null"], "description": "Seconds, edit_channel only."},
                "who_can_post": {"type": ["string", "null"], "enum": ["everyone", "only me", None]},
                "category": {**TEXT, "description": "add_channel only: an existing category."},
                "tags": {"type": "array", "items": {"type": "string"}, "description": "Forum tags to add."},
            }}},
    },
}
SYSTEM = """You turn a Discord server owner's request into changes to their server. The server is for RustTD6, a free
fan-made game. Fill in the form with only what the owner asked for, and use null for fields that don't apply.
Text that members will read is short and casual, with no em dashes. If the request is unclear, or the form can't
do it, return no actions and say so in reply. The owner sees every change and approves it before it happens."""


def pick(items, name, what):
    exact = [i for i in items if i.name == (name or "").lstrip("#")]
    found = exact or [i for i in items if ops.norm(i.name) == ops.norm(name or "") and ops.norm(name or "")]
    if len(found) != 1:
        raise ops.Problem(f"I couldn't tell which {what} you mean by \"{name}\".")
    return found[0]


async def to_actions(bot, guild, form):
    out = []
    channels = [c for c in guild.channels if ops.kind_of(c) in ("text", "announcement", "forum", "voice")]
    for step in form["actions"]:
        do, name, text = step["do"], step["name"], step["text"]
        tags = [{"name": t.strip()[:20]} for t in step["tags"] if t.strip()][:20]
        who = None if step["who_can_post"] is None else step["who_can_post"] == "only me"
        if do == "add_channel":
            category = pick(guild.categories, step["category"], "category") if step["category"] else None
            action = ops.add_channel(guild, name, step["kind"] or "text", text or "", bool(who), category,
                                     tags if step["kind"] == "forum" else ())
        elif do == "edit_channel":
            channel = pick(channels, name, "channel")
            action = ops.edit_channel(channel, step["new_name"], text, step["slowmode"], who,
                                      tags if ops.kind_of(channel) == "forum" else ())
        elif do == "delete_channel":
            action = ops.delete_channel(pick(channels, name, "channel"))
        elif do == "add_role":
            action = ops.add_role(guild, name)
        elif do == "delete_role":
            action = ops.delete_role(pick(guild.roles, name, "role"))
        elif do == "post":
            action = ops.post(pick(channels, name, "channel"), text)
        elif do == "change_rules":
            message = await setup_feature.rules_message(bot, guild)
            if not message:
                raise ops.Problem("I don't have a rules message to change. Use `/rules`.")
            action = ops.edit_message(message, text, "the rules")
        else:
            raise ops.Problem("I don't know how to do that one.")
        if action:
            out.append(action)
    return out


class AskCog(commands.Cog):
    def __init__(self, bot):
        self.bot = bot

    async def form_for(self, guild, request):
        import anthropic  # only needed when this is turned on
        message = await setup_feature.rules_message(self.bot, guild)
        server = {
            "channels": [{"name": c.name, "kind": ops.kind_of(c), "topic": getattr(c, "topic", None)} for c in guild.channels],
            "roles": [r.name for r in guild.roles if not r.is_default() and not r.managed],
            "rules": message.content if message else None,
        }
        async with anthropic.AsyncAnthropic(api_key=store.secret("ai_key"), timeout=90) as client:
            answer = await client.messages.create(
                model=self.bot.config["ai_model"], max_tokens=16000, system=SYSTEM,
                output_config={"effort": "low", "format": {"type": "json_schema", "schema": FORM}},
                messages=[{"role": "user", "content": f"The server now:\n{json.dumps(server)}\n\nThe owner's request:\n{request}"}])
        if answer.stop_reason != "end_turn":
            raise ops.Problem("The AI didn't give a usable answer. Try saying it another way.")
        return json.loads("".join(b.text for b in answer.content if b.type == "text"))

    @app_commands.command(description="Say what to change in plain words. Needs a paid AI key.")
    async def ask(self, interaction: discord.Interaction, request: app_commands.Range[str, 1, 2000]):
        if not store.secret("ai_key"):
            return await confirm.say(interaction, "Plain words are off, because they need a paid AI key. "
                                     "`/help` shows the free commands. You can also tell Claude Code on your computer what to change.")
        await interaction.response.defer(ephemeral=True, thinking=True)
        try:
            form = await self.form_for(interaction.guild, request)
            actions = await to_actions(self.bot, interaction.guild, form)
        except ImportError:
            return await confirm.say(interaction, "The AI add-on isn't installed on the mini PC. Have Claude Code install `requirements-ai.txt`.")
        except (ops.Problem, discord.HTTPException) as error:
            return await confirm.say(interaction, ops.why(error))
        except Exception as error:
            log.warning("the AI request failed: %s", type(error).__name__)
            return await confirm.say(interaction, f"The AI request didn't work ({type(error).__name__}). Nothing changed.")
        if not actions:
            return await confirm.say(interaction, form["reply"] or "There's nothing to change.")
        await confirm.ask(interaction, self.bot, f"{form['reply']}\n\nI'd do this:", actions)


async def setup(bot):
    await bot.add_cog(AskCog(bot))
