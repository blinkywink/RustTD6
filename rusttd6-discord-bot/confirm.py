"""Show a plan, wait for the owner to press a button, then do it."""
import logging

import discord

import ops

log = logging.getLogger("bot")
OFF = discord.AllowedMentions.none()


def pieces(text, size=1900):
    """Split at line ends so nothing in a plan gets cut off."""
    out, now = [], ""
    for line in text.splitlines():
        while len(line) > size:
            if now:
                out.append(now)
                now = ""
            out.append(line[:size])
            line = "> " + line[size:]
        if now and len(now) + len(line) + 1 > size:
            out.append(now)
            now = ""
        now = f"{now}\n{line}" if now else line
    return out + [now] if now else out


async def say(interaction, text, view=None):
    parts = pieces(text) or ["(nothing)"]
    for i, part in enumerate(parts):
        extra = {"view": view} if view and i == len(parts) - 1 else {}
        sent = await _send(interaction, part, **extra)
        if extra:
            view.message = sent


async def _send(interaction, part, **extra):
    if interaction.response.is_done():
        return await interaction.followup.send(part, ephemeral=True, allowed_mentions=OFF, wait=True, **extra)
    await interaction.response.send_message(part, ephemeral=True, allowed_mentions=OFF, **extra)
    return await interaction.original_response()


async def run_all(interaction, actions, finished="Done."):
    """Run in order and stop at the first failure, saying what did and didn't happen."""
    for i, action in enumerate(actions):
        try:
            await action.run()
        except Exception as error:
            if not isinstance(error, (ops.Problem, discord.HTTPException)):
                log.exception("a change failed")
            left = len(actions) - i
            await say(interaction, f"I did {i} of {len(actions)} and then stopped. {left} left, starting with this one:\n"
                                   f"{action.text}\n\n{ops.why(error)}\nNothing was undone. You can run the same command again.")
            return False
    await say(interaction, finished)
    return True


class Ask(discord.ui.View):
    """Two buttons that only the owner can press. `recheck` can rebuild the plan right before it runs."""

    def __init__(self, owner_id, actions, finished="Done.", recheck=None, on_start=None, on_done=None):
        super().__init__(timeout=600)
        self.owner_id, self.actions, self.finished = owner_id, actions, finished
        self.recheck, self.on_start, self.on_done = recheck, on_start, on_done
        self.message, self.used = None, False
        if any(a.deletes for a in actions):
            self.go.label, self.go.style = "Delete it", discord.ButtonStyle.danger
            if len(actions) > 1:
                self.go.label = "Do it, deletes included"

    async def interaction_check(self, interaction):
        if interaction.user.id == self.owner_id:
            return True
        await interaction.response.send_message("Only the server owner can use this.", ephemeral=True)
        return False

    async def close(self, interaction, note):
        self.used = True
        self.stop()
        for child in self.children:
            child.disabled = True
        await interaction.response.edit_message(view=self)
        if note:
            await say(interaction, note)

    @discord.ui.button(label="Do it", style=discord.ButtonStyle.success)
    async def go(self, interaction, _button):
        if self.used:  # a double press must not run it twice
            return await interaction.response.defer()
        await self.close(interaction, None)
        if self.recheck:
            again = await self.recheck()
            if [a.text for a in again] != [a.text for a in self.actions]:
                return await say(interaction, "The server changed since I showed you that, so I didn't do anything. Run the command again.")
        if self.on_start:
            self.on_start()
        if await run_all(interaction, self.actions, self.finished) and self.on_done:
            self.on_done()

    @discord.ui.button(label="Cancel", style=discord.ButtonStyle.secondary)
    async def cancel(self, interaction, _button):
        await self.close(interaction, "Cancelled. Nothing changed.")

    async def on_timeout(self):
        for child in self.children:
            child.disabled = True
        try:
            if self.message:
                await self.message.edit(view=self)
        except discord.HTTPException:
            pass


async def ask(interaction, bot, intro, actions, **options):
    numbered = "\n".join(f"{i}. {a.text}" for i, a in enumerate(actions, 1))
    await say(interaction, f"{intro}\n{numbered}", Ask(bot.owner_id, actions, **options))
