# For Claude Code

A small discord.py bot for one server. Read README.md first for what it does.

## Rules
- The bot token and the AI key are in `$BOT_DATA` (`/var/lib/rusttd6-bot`). Never open, print, copy, log or commit them.
  To replace the token use `rusttd6-bot set-token`.
- This machine runs other things too. Never stop, restart, update or reconfigure them, and never reboot the machine.
- Don't change the Discord server from the shell. Edit `layout.json`, then the owner runs `/setup` in Discord, sees the plan and
  presses the button. Deleting is always done by the owner, in Discord.
- Anything members will read is written as the owner: casual, short, no em dashes.
- No BTD6 game files anywhere, and no Ninja Kiwi art or logos.

## Where things are
- `layout.json`: the sections, channels, roles, colors, rules text and AutoMod settings. Read fresh on each `/setup`, no
  restart needed. `"section_emojis": false` drops the emojis from the section titles. Each channel, section and role has a `key` that must never change, since the bot remembers channels by it. Change `name` to rename a
  channel or section.
  Taking an entry out does not delete the channel.
- `config.json`: IDs, the GitHub repo, which release tags count as a game version, and the AI model. Restart after a change.
- `ops.py`: every change the bot can make, as an `Action` with a description and a `run`. New powers go here, so slash
  commands, `/setup` and `/ask` share the same checks.
- `confirm.py`: shows actions and waits for the button. Anything that deletes must go through `confirm.ask`.
- `features/`: one file per feature. To add one, write a cog with `async def setup(bot)` and add it to `FEATURES` in `bot.py`.
  Commands are owner-only and limited to the owner's server by `OwnerTree` in `bot.py`. If a feature ever has buttons for
  members, check there what they may do.
- If a feature needs a new Discord permission, add it to `PERMS` in `ops.py`. The owner then opens the `rusttd6-bot invite` link again.
- `state.json` in `$BOT_DATA`: which channels the bot knows and what it already posted.

## After a change
1. `python -m pytest -q tests` in a separate venv with `requirements.txt`, `pytest` and `anthropic`. It uses a pretend
   Discord and never touches the real one.
2. `rusttd6-bot restart`, then `rusttd6-bot logs`. "ready in RustTD6" means it's working.

`install/linux.sh` needs systemd and Python 3.10 or newer. Without them, run `bot.py` some other way that starts at boot, as
its own user, with `BOT_DATA` set to a folder only that user can read. Exit code 78 means the token is missing or wrong, so
don't restart on that one.
