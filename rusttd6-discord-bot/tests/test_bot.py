"""Run with:  python -m pytest -q tests      (needs: pip install pytest)"""
import asyncio
import copy
import json
import os
import sys
import tempfile
from contextlib import asynccontextmanager
from pathlib import Path

os.environ["BOT_DATA"] = tempfile.mkdtemp()
os.environ["NO_PROXY"] = "127.0.0.1"
for name in ("HTTPS_PROXY", "HTTP_PROXY", "https_proxy", "http_proxy"):
    os.environ.pop(name, None)
sys.path[:0] = [str(Path(__file__).parent), str(Path(__file__).parents[1])]

import discord  # noqa: E402
import pytest  # noqa: E402
import yarl  # noqa: E402

import bot as bot_module  # noqa: E402
import confirm  # noqa: E402
import ops  # noqa: E402
import store  # noqa: E402
from fake_discord import BOT, EVERYONE, GUILD, OWNER, STRANGER, P, FakeDiscord, Refuse  # noqa: E402
from features import ask  # noqa: E402

PERMS = ops.PERMS.value
SHIPPED = store.config()
store.config = lambda: {**SHIPPED, "application_id": BOT, "guild_id": GUILD, "owner_id": OWNER}


@asynccontextmanager
async def running(perms=PERMS, keep_state=False, before=None, ready=True, **options):
    if not keep_state:
        (store.DATA / "state.json").unlink(missing_ok=True)
        (store.DATA / "ai_key").unlink(missing_ok=True)
    fake = await FakeDiscord(perms, **options).start()
    if before:
        before(fake)
    async with connected(fake, ready) as bot:
        yield fake, bot
    await fake.runner.cleanup()


@asynccontextmanager
async def connected(fake, ready=True):
    discord.http.Route.BASE = fake.url + "/api/v10"
    discord.gateway.DiscordWebSocket.DEFAULT_GATEWAY = yarl.URL(fake.url.replace("http", "ws") + "/ws")
    bot = bot_module.Bot()
    task = asyncio.create_task(bot.start(fake.token))
    for _ in range(500):
        await asyncio.sleep(0.01)
        if task.done():
            task.result()
        if bot.is_ready() and (GUILD in fake.commands or not ready):
            break
    await asyncio.sleep(0.05)
    try:
        yield bot
    finally:
        await bot.close()
        await asyncio.gather(task, return_exceptions=True)


SECTIONS = ["📌 START HERE", "💬 COMMUNITY", "⚙️ RUSTTD6", "🔊 VOICE"]
NEW_ONLY = {"📌 START HERE": ["announcements", "releases"], "💬 COMMUNITY": ["find-co-op", "clips"],
            "⚙️ RUSTTD6": ["mods", "bugs", "suggestions"], "🔊 VOICE": ["Co-op 1", "Co-op 2"]}


def inside(fake):
    """What's in each section, in the order Discord shows it."""
    order = lambda c: (c["position"], int(c["id"]))  # noqa: E731
    out = {}
    for c in sorted((c for c in fake.channels.values() if c["type"] != 4), key=order):
        parent = fake.channels[c["parent_id"]]["name"] if c["parent_id"] else None
        out.setdefault(parent, []).append(c["name"])
    return out


def section_order(fake):
    return [c["name"] for c in sorted((c for c in fake.channels.values() if c["type"] == 4), key=lambda c: (c["position"], int(c["id"])))]


def go(test):
    def wrapped(*args, **kwargs):
        asyncio.run(asyncio.wait_for(test(*args, **kwargs), 60))
    wrapped.__name__ = test.__name__
    return wrapped


def changes(fake):
    """Calls that change the server, leaving out command sync and replies to the owner."""
    return [c for c in fake.calls if c[0] != "GET" and c[1].split("/")[1] in ("guilds", "channels")]


@go
async def test_first_setup_shows_the_plan_then_builds_it():
    async with running() as (fake, bot):
        before = copy.deepcopy(fake.channels)
        plan = await fake.command("setup")
        assert changes(fake) == []  # nothing before the button
        for word in ("RustTD6", "#announcements", "#releases", "#find-co-op", "#bugs", "#mods", "#clips", "#suggestions", "Co-op 1", "📌 START HERE",
                     "Moderator", "#2482F0", "spam", "No BTD6 game files"):
            assert word in plan, word
        assert "One bug per post" in plan and "which RustTD6 version you're on" in plan  # everything members will read
        assert "**#general** is already there" in plan and "**#rules** is already there" in plan
        said = await fake.press("Do it")
        assert "All set" in said, said
        assert "Tidy up" in plan
        names = [c["name"] for c in fake.channels.values()]
        assert sorted(names) == sorted(["Text Channels", "Voice Channels", "general", "General", "rules", "moderator-only", *SECTIONS,
                                        "announcements", "releases", "find-co-op", "clips", "bugs", "mods", "suggestions",
                                        "Co-op 1", "Co-op 2"])
        assert inside(fake) == {**NEW_ONLY, "Text Channels": ["general"], "Voice Channels": ["General"], None: ["rules", "moderator-only"]}
        assert fake.by_name("suggestions")["type"] == fake.by_name("clips")["type"] == 0 and fake.by_name("Co-op 1")["type"] == 2
        assert fake.by_name("announcements")["type"] == 5
        assert fake.by_name("bugs")["type"] == fake.by_name("mods")["type"] == 15
        blue, green = (next(r for r in fake.roles if r["name"] == n) for n in ("RustTD6", "Moderator"))
        assert (blue["color"], blue["permissions"], green["color"]) == (0x2482F0, "0", 0x2ECC71)
        assert fake.member_roles == {OWNER: [blue["id"]], BOT: [blue["id"]]}
        fixed = next(t for t in fake.by_name("bugs")["available_tags"] if t["name"] == "Fixed")
        assert fixed["moderated"] is True
        # members can read but not post in these, and the bot can post
        for name in ("announcements", "releases", "rules"):
            assert not fake.perms(fake.by_name(name), member=False) & P["send"]
            assert fake.perms(fake.by_name(name)) & P["send"]
        # what was there is still the same, apart from the bot letting itself post in #rules
        for cid, old in before.items():
            new = copy.deepcopy(fake.channels[cid])
            if old["name"] == "rules":
                new["permission_overwrites"] = [o for o in new["permission_overwrites"] if o["id"] != "901"]
            assert new == old
        rules = fake.messages[fake.by_name("rules")["id"]]
        assert len(rules) == 1 and f"<#{fake.by_name('bugs')['id']}>" in rules[0]["content"] and "{#" not in rules[0]["content"]
        assert {r["trigger_type"] for r in fake.rules} == {3, 5} and all(r["enabled"] for r in fake.rules)
        assert fake.intents == discord.Intents(guilds=True).value


@go
async def test_second_setup_and_a_restart_change_nothing():
    async with running() as (fake, bot):
        await fake.command("setup")
        await fake.press("Do it, and tidy up")
        count = len(changes(fake))
        assert "Nothing to do" in await fake.command("setup")
        await bot.close()
        async with connected(fake):
            assert "Nothing to do" in await fake.command("setup")
        assert len(changes(fake)) == count


@go
async def test_slow_gateway_still_links_the_new_channels():
    async with running() as (fake, bot):
        fake.event_delay = 0.5
        await fake.command("setup")
        await fake.press("Do it")
        rules = fake.messages[fake.by_name("rules")["id"]]
        assert f"<#{fake.by_name('mods')['id']}>" in rules[0]["content"]


@go
async def test_a_failure_halfway_is_told_and_a_second_run_finishes():
    async with running() as (fake, bot):
        hits = []

        def fail(method, path):
            if method == "POST" and path.endswith("/channels"):
                hits.append(1)
                if len(hits) == 3:
                    return Refuse(403, 50013, "Missing Permissions")
        fake.fail = fail
        await fake.command("setup")
        said = await fake.press("Do it")
        assert "I did 2 of" in said and "not allowed" in said
        fake.fail = None
        await fake.command("setup")
        assert "All set" in await fake.press("Do it")
        names = [c["name"] for c in fake.channels.values()]
        assert len(names) == len(set(names)) and "mods" in names
        assert len(fake.messages[fake.by_name("rules")["id"]]) == 1


@go
async def test_only_the_owner_can_do_anything():
    async with running() as (fake, bot):
        for name, options in (("setup", {}), ("channel add", {"name": "x"}), ("post", {"channel": fake.by_name("rules")}), ("help", {})):
            assert "Only the server owner" in await fake.command(name, who=STRANGER, **options)
        await fake.command("setup")
        assert "Only the server owner" in await fake.press("Do it", who=STRANGER)
        assert changes(fake) == [] and fake.modals == []
        assert all(c["default_member_permissions"] == str(P["admin"]) for c in fake.commands[GUILD])


@go
async def test_someone_elses_server_gets_no_commands():
    async with running(owner=STRANGER, ready=False) as (fake, bot):
        assert fake.commands == {} and bot.allowed == set()


@go
async def test_without_community_it_explains_and_changes_nothing():
    async with running(community=False) as (fake, bot):
        assert "Enable Community" in await fake.command("setup")
        assert changes(fake) == []


@go
async def test_missing_permissions_are_named():
    async with running(perms=PERMS & ~P["roles"]) as (fake, bot):
        said = await fake.command("setup")
        assert "manage roles" in said and "oauth2/authorize" in said and changes(fake) == []


@go
async def test_cancel_and_double_press():
    async with running() as (fake, bot):
        await fake.command("setup")
        assert "Nothing changed" in await fake.press("Cancel")
        assert changes(fake) == []
        await fake.command("setup")
        await asyncio.gather(fake.press("Do it"), fake.press("Do it"))
        await asyncio.sleep(0.5)
        names = [c["name"] for c in fake.channels.values()]
        assert len(names) == len(set(names))


@go
async def test_a_change_between_plan_and_press_stops_it():
    async with running() as (fake, bot):
        await fake.command("setup")
        fake.tell("CHANNEL_CREATE", fake.channels[fake.seed("bugs", 0)])
        await asyncio.sleep(0.05)
        assert "changed since" in await fake.press("Do it")
        assert changes(fake) == []


@go
async def test_rules_channel_with_messages_is_left_alone():
    async with running(before=lambda f: f.add_message(f.by_name("rules")["id"], "my own rules")) as (fake, bot):
        plan = await fake.command("setup")
        assert "already has messages" in plan and "Post these rules" not in plan
        await fake.press("Do it")
        assert len(fake.messages[fake.by_name("rules")["id"]]) == 1


@go
async def test_layout_edits_become_a_plan(tmp_path_factory=None):
    async with running() as (fake, bot):
        await fake.command("setup")
        await fake.press("Do it")
        real, new = store.layout, store.layout()
        at = {c["key"]: c for c in new["channels"]}
        at["find-co-op"]["name"] = "looking-for-group"
        at["bugs"]["tags"].append({"name": "Sound"})
        new["channels"].append({"key": "memes", "name": "memes", "kind": "text", "section": "community", "topic": "Funny stuff."})
        new["rules_text"] += "\nFunny stuff goes in {#memes}. Have fun."
        store.layout = lambda: copy.deepcopy(new)
        try:
            plan = await fake.command("setup")
            assert "looking-for-group" in plan and "Sound" in plan and "#memes" in plan and "Have fun." in plan
            assert "All set" in await fake.press("Do it")
            assert "memes" in inside(fake)["💬 COMMUNITY"] and fake.by_name("looking-for-group")
            assert len(fake.by_name("bugs")["available_tags"]) == 8
            rules = fake.messages[fake.by_name("rules")["id"]]
            assert len(rules) == 1 and rules[0]["content"].endswith(f"goes in <#{fake.by_name('memes')['id']}>. Have fun.")
            assert "Nothing new to add" in await fake.command("setup")
        finally:
            store.layout = real


@go
async def test_channels_by_command():
    async with running() as (fake, bot):
        assert "Done" in await fake.command("channel add", name="clips", topic="Your best moments")
        clips = fake.by_name("clips")
        assert "Done" in await fake.command("channel edit", channel=clips, new_name="highlights", slowmode=10, who_can_post="only me")
        assert clips["name"] == "highlights" and clips["rate_limit_per_user"] == 10 and clips["topic"] == "Your best moments"
        assert not fake.perms(clips, member=False) & P["send"] and fake.perms(clips) & P["send"]
        await fake.command("channel edit", channel=clips, who_can_post="everyone")
        assert fake.perms(clips, member=False) & P["send"]
        assert "Done" in await fake.command("channel add", name="ideas", kind="forum", tags="Tower, Map")
        assert [t["name"] for t in fake.by_name("ideas")["available_tags"]] == ["Tower", "Map"]
        assert "Only forums" in await fake.command("channel add", name="x", tags="a")
        # delete asks first
        said = await fake.command("channel delete", channel=clips)
        assert "for good" in said and clips["id"] in fake.channels
        await fake.press("Cancel")
        assert clips["id"] in fake.channels
        await fake.command("channel delete", channel=clips)
        assert "Done" in await fake.press("Delete it")
        assert clips["id"] not in fake.channels
        assert "can't be deleted" in await fake.command("channel delete", channel=fake.by_name("rules"))


TIDY = {"📌 START HERE": ["rules", "announcements", "releases"], "💬 COMMUNITY": ["general", "find-co-op", "clips"],
        "⚙️ RUSTTD6": ["mods", "bugs", "suggestions"], "🔊 VOICE": ["Co-op 1", "Co-op 2"],
        "Voice Channels": ["General"], None: ["moderator-only"]}


@go
async def test_tidy_up_gives_the_whole_layout_and_keeps_messages():
    for later in (False, True):  # in one go, or as a second /setup
        async with running(before=lambda f: f.add_message(f.by_name("general", 0)["id"], "hi")) as (fake, bot):
            before = copy.deepcopy(fake.channels)
            await fake.command("setup")
            if later:
                await fake.press("Do it")
                assert section_order(fake)[0] == "Text Channels"
                assert "Nothing new to add" in await fake.command("setup")
                assert "All set" in await fake.press("Tidy up")
            else:
                assert "All set" in await fake.press("Do it, and tidy up")
            assert inside(fake) == TIDY
            assert section_order(fake) == [*SECTIONS, "Text Channels", "Voice Channels"]
            for name in ("general", "rules"):
                old = next(c for c in before.values() if c["name"] == name and c["type"] == 0)
                new = fake.channels[old["id"]]
                assert new["topic"] == old["topic"]
                assert [o for o in new["permission_overwrites"] if o["id"] != "901"] == old["permission_overwrites"]
            assert [m["content"] for m in fake.messages[fake.by_name("general", 0)["id"]]] == ["hi"]
            assert "Nothing to do" in await fake.command("setup")
            # the empty leftover can go, the ones with channels can't
            assert "still has channels" in await fake.command("channel delete", channel=fake.by_name("Voice Channels"))
            assert "empty section" in await fake.command("channel delete", channel=fake.by_name("Text Channels"))
            await fake.press("Delete it")
            assert "Text Channels" not in section_order(fake)


@go
async def test_section_emojis_can_be_dropped():
    async with running() as (fake, bot):
        await fake.command("setup")
        await fake.press("Do it, and tidy up")
        real, new = store.layout, {**store.layout(), "section_emojis": False}
        store.layout = lambda: copy.deepcopy(new)
        try:
            assert "Rename the section" in await fake.command("setup")
            await fake.press("Do it")
            assert section_order(fake)[:4] == ["START HERE", "COMMUNITY", "RUSTTD6", "VOICE"]
            assert "Nothing to do" in await fake.command("setup")
        finally:
            store.layout = real


@go
async def test_a_deleted_section_stays_deleted():
    async with running() as (fake, bot):
        await fake.command("setup")
        await fake.press("Do it")
        voice = fake.by_name("🔊 VOICE")
        for c in list(fake.channels.values()):
            if c["parent_id"] == voice["id"]:
                await fake.command("channel delete", channel=c)
                await fake.press("Delete it")
        await fake.command("channel delete", channel=voice)
        await fake.press("Delete it")
        said = await fake.command("setup")
        assert "was deleted, so I'm leaving it out" in said and "Add " not in said


@go
async def test_a_deleted_channel_stays_deleted():
    async with running() as (fake, bot):
        await fake.command("setup")
        await fake.press("Do it")
        await fake.command("channel delete", channel=fake.by_name("mods"))
        await fake.press("Delete it")
        assert "leaving it out" in await fake.command("setup")
        assert not any(c["name"] == "mods" for c in fake.channels.values())


@go
async def test_roles_ask_before_delete():
    async with running() as (fake, bot):
        await fake.command("role add", name="Co-op", can_be_tagged=True)
        role = next(r for r in fake.roles if r["name"] == "Co-op")
        assert role["mentionable"] and role["permissions"] in ("0", 0)
        await fake.command("role delete", role=role)
        assert role in fake.roles
        await fake.press("Delete it")
        assert role not in fake.roles


@go
async def test_posting_and_editing():
    async with running() as (fake, bot):
        await fake.command("setup")
        await fake.press("Do it")
        room = fake.by_name("announcements")
        await fake.command("post", channel=room)
        assert "Done" in await fake.submit("hello @everyone")
        sent = fake.messages[room["id"]][-1]
        assert sent["content"] == "hello @everyone"
        await fake.menu("Edit this post", sent)
        await fake.submit("hello")
        assert sent["content"] == "hello"
        theirs = fake.add_message(room["id"], "not mine", STRANGER)
        assert "my own posts" in await fake.menu("Edit this post", theirs)
        await fake.command("rules")
        await fake.submit("be nice")
        assert fake.messages[fake.by_name("rules")["id"]][0]["content"] == "be nice"
        assert "Nothing new to add" in await fake.command("setup")  # doesn't put the old rules back


RELEASES = [{"tag_name": t, "name": n, "draft": False, "prerelease": False, "published_at": d} for t, n, d in (
    ("v0.876", "Version 0.876", "2026-12-20T10:00:00Z"), ("data-5bf4", "Game data 58.2", "2026-12-20T09:00:00Z"),
    ("python-runtime-b2", "Python runtime", "2026-11-24T00:00:00Z"))]


def feed(*ids):
    entries = "".join(f"<entry><yt:videoId>{i}</yt:videoId><title>Vid {i} &amp; more</title></entry>" for i in ids)
    return f'<feed xmlns:yt="http://www.youtube.com/xml/schemas/2015" xmlns="http://www.w3.org/2005/Atom">{entries}</feed>'


@go
async def test_new_versions_and_videos_get_posted_once():
    from aiohttp import web
    async with running() as (fake, bot):
        out = {"releases": list(RELEASES), "feed": feed("a"), "status": 200}
        app = web.Application()

        async def github(_):
            return web.json_response(out["releases"], status=out["status"])

        async def youtube(_):
            return web.Response(text=out["feed"])
        app.router.add_get("/r", github)
        app.router.add_get("/y", youtube)
        runner = web.AppRunner(app)
        await runner.setup()
        site = web.TCPSite(runner, "127.0.0.1", 0)
        await site.start()
        base = f"http://127.0.0.1:{site._server.sockets[0].getsockname()[1]}"
        live = sys.modules["features.alerts"]  # the copy that the bot loaded
        live.GITHUB, live.YOUTUBE = base + "/r?{}", base + "/y?{}"
        await fake.command("setup")
        await fake.press("Do it")
        cog, guild = bot.get_cog("Alerts"), bot.guild()
        room = fake.messages[fake.by_name("releases")["id"]]
        await cog.check()
        assert room == []  # old versions aren't posted
        out["releases"] = [{**RELEASES[0], "tag_name": "v0.877", "name": "Version 0.877", "published_at": "2026-12-31T00:00:00Z"},
                           {**RELEASES[1], "tag_name": "data-new"}] + RELEASES
        fake.fail = lambda m, p: Refuse(403, 50013, "no") if m == "POST" and p.endswith("/messages") else None
        await cog.check()
        fake.fail = None
        await cog.check()
        await cog.check()
        assert len(room) == 1 and "0.877" in room[0]["content"] and "releases/tag/v0.877" in room[0]["content"]
        out["status"] = 500
        await cog.check()  # GitHub being down doesn't break it
        out["status"] = 200
        assert "24 characters" in await fake.command("alerts", what="youtube videos", turn="on", post_in=fake.by_name("general", 0))
        await fake.command("alerts", what="youtube videos", turn="on", post_in=fake.by_name("general", 0), youtube_id="UC" + "x" * 22)
        await asyncio.sleep(0.2)
        chat = fake.messages[fake.by_name("general", 0)["id"]]
        assert chat == []
        out["feed"] = feed("b", "a")
        await cog.check()
        await cog.check()
        assert len(chat) == 1 and "watch?v=b" in chat[0]["content"]
        # off, and back on without posting what came out meanwhile
        await fake.command("alerts", what="new versions", turn="off")
        out["releases"] = [{**RELEASES[0], "tag_name": "v0.878"}] + out["releases"]
        await cog.check()
        await fake.command("alerts", what="new versions", turn="on")
        await asyncio.sleep(0.2)
        assert len(room) == 1
        await runner.cleanup()


def step(do, **given):
    return {"do": do, "name": None, "new_name": None, "kind": None, "text": None, "slowmode": None, "who_can_post": None,
            "category": None, "tags": [], **given}


@go
async def test_plain_words_are_off_without_a_key():
    async with running() as (fake, bot):
        assert "paid AI key" in await fake.command("ask", request="add a clips channel")


@go
async def test_plain_words_show_a_plan_first():
    async with running() as (fake, bot):
        store.save_secret("ai_key", "sk-ant-test")
        answer = {"reply": "Sure.", "actions": [step("add_channel", name="clips", kind="text", text="Best moments"),
                                                step("delete_channel", name="#general")]}

        async def form_for(guild, request):
            return answer
        bot.get_cog("AskCog").form_for = form_for
        said = await fake.command("ask", request="add clips, delete general")
        assert "#clips" in said and "for good" in said and changes(fake) == []
        await fake.press("Do it, deletes included")
        assert fake.by_name("clips")
        answer["actions"] = [step("delete_channel", name="nope")]
        assert "couldn't tell which" in await fake.command("ask", request="x")
        answer["actions"] = [step("add_channel", name="y", kind="forum", text="z" * 5000)]
        assert "too long" in await fake.command("ask", request="x")


@go
async def test_the_ai_request_has_the_right_shape():
    anthropic = pytest.importorskip("anthropic")
    from aiohttp import web
    got = {}

    async def messages(request):
        got.update(await request.json(), key=request.headers["Authorization"])
        text = json.dumps({"reply": "ok", "actions": []})
        return web.json_response({"id": "m", "type": "message", "role": "assistant", "model": got["model"], "stop_reason": "end_turn",
                                  "stop_sequence": None, "content": [{"type": "text", "text": text}], "usage": {"input_tokens": 1, "output_tokens": 1}})
    app = web.Application()
    app.router.add_post("/v1/messages", messages)
    runner = web.AppRunner(app)
    await runner.setup()
    site = web.TCPSite(runner, "127.0.0.1", 0)
    await site.start()
    os.environ["ANTHROPIC_BASE_URL"] = f"http://127.0.0.1:{site._server.sockets[0].getsockname()[1]}"
    try:
        async with running() as (fake, bot):
            store.save_secret("ai_key", "sk-ant-test")
            fake.add_message(fake.by_name("general", 0)["id"], "a member's private words")
            assert await fake.command("ask", request="hi") == "ok"
        assert got["key"] == "Bearer sk-ant-test" and got["output_config"]["format"]["schema"] == ask.FORM
        assert "private words" not in json.dumps(got)
    finally:
        del os.environ["ANTHROPIC_BASE_URL"]
        await runner.cleanup()


@go
async def test_works_without_ids_in_the_config():
    real, store.config = store.config, lambda: {**SHIPPED, "application_id": None, "guild_id": None, "owner_id": None}
    try:
        async with running() as (fake, bot):
            assert bot.owner_id == int(OWNER) and "Here's what I'd do" in await fake.command("setup")
            assert "Only the server owner" in await fake.command("setup", who=STRANGER)
    finally:
        store.config = real


@go
async def test_a_different_server_than_the_one_in_the_config():
    real, store.config = store.config, lambda: {**SHIPPED, "guild_id": "777", "owner_id": OWNER}
    try:
        async with running(ready=False) as (fake, bot):
            assert fake.commands == {} and bot.allowed == set()
    finally:
        store.config = real


def test_long_plans_are_split_not_cut():
    text = "\n".join(f"line {i} " + "x" * (i % 300) for i in range(200)) + "\n" + "y" * 5000
    parts = confirm.pieces(text)
    assert all(0 < len(p) <= 1900 for p in parts)
    assert sum(p.count("y") for p in parts) == 5000 and all(f"line {i} " in "\n".join(parts) for i in range(200))


def test_member_texts():
    raw = json.dumps(store.layout(), ensure_ascii=False)
    assert "\u2014" not in raw and "\u2013" not in raw


def test_secrets_are_private_files():
    store.save_secret("token", "abc")
    assert (store.DATA / "token").stat().st_mode & 0o777 == 0o600
    (store.DATA / "token").unlink()


@go
async def test_a_wrong_token_stops_for_good():
    fake = await FakeDiscord(PERMS).start()
    discord.http.Route.BASE = fake.url + "/api/v10"
    bot = bot_module.Bot()
    with pytest.raises(discord.LoginFailure):
        await bot.start("bad")
    await bot.close()
    await fake.runner.cleanup()
