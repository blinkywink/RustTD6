# RustTD6 Discord bot

Sets up the RustTD6 Discord server, then stays on so you can keep changing things by typing commands in Discord.
Only your Discord account can use it, and only in your server.

## Commands

| Command | What it does |
|---|---|
| `/setup` | Shows what's missing from the plan in `layout.json`, and adds it when you press the button |
| `/channel add`, `edit`, `delete` | Text, forum, announcement and voice channels |
| `/role add`, `delete` | Roles |
| `/rules` | Changes the rules message |
| `/post` | Posts something as the bot |
| `/alerts` | Turns posts about new RustTD6 versions or YouTube videos on and off |
| `/ask` | Plain words, like "add a clips channel". Off until you add a paid Anthropic API key |
| `/help` | This list |

To change one of the bot's posts, right-click it (hold it on a phone), then Apps, Edit this post.

It asks before it deletes anything, and `/setup` never changes or deletes what was already there. Two
exceptions: if it can't post in your rules channel, it gives itself permission to, and the separate "tidy up" button moves
channels you already had into the new sections.

## Changing it in plain words for free

Tell Claude Code on your computer something like "on the mini PC, add a #clips channel to the RustTD6 bot's layout".
It edits `layout.json`, and then you type `/setup` in Discord to see and approve the change.

## On the mini PC

Install or update: `sudo sh install/linux.sh`

`rusttd6-bot set-token`, `invite`, `restart`, `status`, `logs`, `set-ai-key`

The bot's memory and the token are in `/var/lib/rusttd6-bot`, which only the bot and root can read.

## Good to know

- New versions come from the public GitHub releases page, checked every 10 minutes. No webhook needed.
- The bot can't read what members write. It never asks Discord for that.
- It doesn't have Administrator.
- If you delete a channel it made, `/setup` leaves it deleted.
- It was tested against a pretend Discord (`tests/`), not the real one, before you got it.
