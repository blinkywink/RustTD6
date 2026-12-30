"""A pretend Discord on this computer: the REST and gateway parts the bot uses, with Discord's documented limits.

It isn't Discord. It checks what the docs say (permissions, Community, lengths), not everything the real one does.
"""
import asyncio
import json

from aiohttp import WSMsgType, web

BOT, OWNER, STRANGER, GUILD = "900", "100", "200", "500"
P = dict(kick=1 << 1, admin=1 << 3, channels=1 << 4, guild=1 << 5, view=1 << 10, send=1 << 11, history=1 << 16, roles=1 << 28,
         webhooks=1 << 29)
EVERYONE = (1 << 6) | (1 << 10) | (1 << 11) | (1 << 16) | (1 << 35) | (1 << 36) | (1 << 38)


def user(uid, name, bot=False):
    return {"id": uid, "username": name, "discriminator": "0", "avatar": None, "global_name": name, "bot": bot}


def answer(data, status=200):  # discord.py wants exactly this content type, with no charset
    return web.Response(body=json.dumps(data).encode(), status=status, headers={"Content-Type": "application/json"})


class Refuse(Exception):
    def __init__(self, status, code, message):
        self.status, self.body = status, {"code": code, "message": message}


class FakeDiscord:
    def __init__(self, bot_perms, community=True, owner=OWNER):
        self.next, self.calls, self.said, self.modals = 1000, [], [], []
        self.token, self.ws, self.seq = "good", None, 0
        self.event_delay, self.fail = 0.0, None  # fail(method, path) -> Refuse or None
        self.commands, self.member_roles = {}, {}
        self.roles = [self.role(GUILD, "@everyone", EVERYONE, 0),
                      {**self.role("901", "RustTD6 bot", bot_perms, 1), "managed": True, "tags": {"bot_id": BOT}}]
        self.channels, self.messages, self.rules = {}, {}, []
        self.guild = {"id": GUILD, "name": "RustTD6", "owner_id": owner, "features": ["COMMUNITY", "NEWS"] if community else [],
                      "rules_channel_id": None, "public_updates_channel_id": None, "system_channel_id": None,
                      "afk_channel_id": None, "afk_timeout": 300, "icon": None, "splash": None, "banner": None, "description": None,
                      "verification_level": 1, "default_message_notifications": 1, "explicit_content_filter": 2, "mfa_level": 0,
                      "premium_tier": 0, "preferred_locale": "en-US", "nsfw_level": 0, "emojis": [], "stickers": [],
                      "member_count": 2, "joined_at": "2026-12-30T00:00:00+00:00", "large": False, "unavailable": False,
                      "system_channel_flags": 0, "premium_progress_bar_enabled": False, "vanity_url_code": None}
        text = self.seed("Text Channels", 4)
        voice = self.seed("Voice Channels", 4)
        self.seed("general", 0, text)
        self.seed("General", 2, voice)
        if community:  # what Discord's own Community setup leaves behind
            read_only = [{"id": GUILD, "type": 0, "allow": "0", "deny": str(P["send"])}]
            self.guild["rules_channel_id"] = self.seed("rules", 0, overwrites=read_only)
            hidden = [{"id": GUILD, "type": 0, "allow": "0", "deny": str(P["view"])}]
            self.guild["public_updates_channel_id"] = self.seed("moderator-only", 0, overwrites=hidden)

    # ---- the pretend server
    def new_id(self):
        self.next += 1
        return str(self.next)

    def role(self, rid, name, perms, position):
        return {"id": rid, "name": name, "permissions": str(perms), "position": position, "color": 0, "hoist": False,
                "colors": {"primary_color": 0, "secondary_color": None, "tertiary_color": None},
                "managed": False, "mentionable": False, "icon": None, "unicode_emoji": None, "flags": 0}

    def seed(self, name, kind, parent=None, overwrites=(), topic=None):
        cid = self.new_id()
        self.channels[cid] = {"id": cid, "type": kind, "name": name, "guild_id": GUILD, "position": len(self.channels),
                              "parent_id": parent, "permission_overwrites": list(overwrites), "topic": topic, "nsfw": False,
                              "rate_limit_per_user": 0, "last_message_id": None, "flags": 0, "bitrate": 64000, "user_limit": 0,
                              "rtc_region": None, "available_tags": []}
        self.messages[cid] = []
        return cid

    def add_message(self, cid, content, author=OWNER, kind=0):
        m = {"id": self.new_id(), "channel_id": cid, "content": content, "author": user(author, "someone", author == BOT),
             "timestamp": "2026-12-30T00:00:00+00:00", "edited_timestamp": None, "tts": False, "mention_everyone": False,
             "mentions": [], "mention_roles": [], "attachments": [], "embeds": [], "pinned": False, "type": kind, "components": [],
             "flags": 0}
        self.messages.setdefault(cid, []).append(m)
        return m

    def by_name(self, name, kind=None):
        found = [c for c in self.channels.values() if c["name"] == name and (kind is None or c["type"] == kind)]
        assert len(found) == 1, (name, found)
        return found[0]

    def base(self):
        out = 0
        for r in self.roles:
            if r["id"] in (GUILD, "901"):
                out |= int(r["permissions"])
        return out

    def perms(self, channel, member=True):
        base = self.base() if member else EVERYONE
        if base & P["admin"]:
            return ~0
        over = {o["id"]: o for o in channel["permission_overwrites"]}
        for who in ([GUILD, "901", BOT] if member else [GUILD]):
            if who in over:
                base = (base & ~int(over[who]["deny"])) | int(over[who]["allow"])
        return base

    def need(self, what, channel=None):
        have = self.base() if channel is None else self.perms(channel)
        if channel is not None and not have & P["view"]:
            raise Refuse(403, 50001, "Missing Access")
        if have != ~0 and not have & P[what]:
            raise Refuse(403, 50013, "Missing Permissions")

    def check_overwrites(self, items):
        for o in items or []:
            if (int(o.get("allow", 0)) | int(o.get("deny", 0))) & ~self.base():
                raise Refuse(403, 50013, "Missing Permissions")

    # ---- gateway
    async def send(self, event, data):
        self.seq += 1
        await self.ws.send_str(json.dumps({"op": 0, "t": event, "s": self.seq, "d": data}))

    def tell(self, event, data):
        data = json.loads(json.dumps(data))

        async def later():
            await asyncio.sleep(self.event_delay)
            if self.ws and not self.ws.closed:
                await self.send(event, data)
        asyncio.get_running_loop().create_task(later())

    async def gateway(self, request):
        self.ws = ws = web.WebSocketResponse()
        await ws.prepare(request)
        await ws.send_str(json.dumps({"op": 10, "d": {"heartbeat_interval": 40000}, "s": None, "t": None}))
        async for m in ws:
            if m.type != WSMsgType.TEXT:
                break
            got = json.loads(m.data)
            if got["op"] == 1:
                await ws.send_str(json.dumps({"op": 11}))
            if got["op"] == 2:
                self.intents = got["d"]["intents"]
                await self.send("READY", {"v": 10, "user": user(BOT, "RustTD6 bot", True), "session_id": "s", "shard": [0, 1],
                                          "resume_gateway_url": self.url.replace("http", "ws") + "/ws",
                                          "guilds": [{"id": GUILD, "unavailable": True}], "application": {"id": BOT, "flags": 0}})
                seen = [c for c in self.channels.values() if self.perms(c) & P["view"]]
                member = {"user": user(BOT, "RustTD6 bot", True), "roles": ["901"], "joined_at": "2026-12-30T00:00:00+00:00",
                          "deaf": False, "mute": False, "flags": 0}
                await self.send("GUILD_CREATE", {**self.guild, "roles": self.roles, "channels": seen, "members": [member],
                                                 "threads": [], "presences": [], "voice_states": [], "stage_instances": [],
                                                 "guild_scheduled_events": [], "soundboard_sounds": []})
        return ws

    # ---- REST
    async def rest(self, request):
        path, method = request.path[len("/api/v10"):], request.method
        raw = await request.read()
        body = json.loads(raw) if raw and "json" in request.content_type else None
        open_route = path.startswith(("/interactions", "/webhooks"))
        self.calls.append((method, path, body))
        try:
            if not open_route and request.headers.get("Authorization") != f"Bot {self.token}":
                raise Refuse(401, 0, "401: Unauthorized")
            refused = self.fail and self.fail(method, path)
            if refused:
                raise refused
            out = self.route(method, path.strip("/").split("/"), body, request)
        except Refuse as no:
            return answer(no.body, no.status)
        return web.Response(status=204) if out is None else answer(out)

    def route(self, method, path, body, request):
        match (method, *path):
            case ("GET", "users", "@me"):
                return user(BOT, "RustTD6 bot", True)
            case ("GET", "oauth2" | "applications", *_):
                return {"id": BOT, "name": "RustTD6 bot", "description": "", "icon": None, "bot_public": False, "flags": 0,
                        "bot_require_code_grant": False, "verify_key": "x", "owner": user(OWNER, "owner"), "team": None, "summary": ""}
            case ("GET", "gateway", "bot"):
                return {"url": self.url.replace("http", "ws") + "/ws", "shards": 1,
                        "session_start_limit": {"total": 1000, "remaining": 999, "reset_after": 0, "max_concurrency": 1}}
            case ("PUT", "applications", _, "guilds", gid, "commands"):
                self.commands[gid] = [{"description": "", **c, "id": self.new_id(), "application_id": BOT, "guild_id": gid, "version": "1",
                                       "default_member_permissions": str(c.get("default_member_permissions"))} for c in body]
                return self.commands[gid]
            case ("GET", "guilds", _, "channels"):
                return [c for c in self.channels.values() if self.perms(c) & P["view"]]
            case ("POST", "guilds", _, "channels"):
                return self.make_channel(body)
            case ("PATCH", "guilds", _, "channels"):
                self.need("channels")
                for item in body:
                    self.channels[str(item["id"])]["position"] = item["position"]
                    self.tell("CHANNEL_UPDATE", self.channels[str(item["id"])])
                return None
            case ("GET", "guilds", _, "members", uid):
                return {"user": user(uid, "someone"), "roles": self.member_roles.get(uid, []), "joined_at": "2026-12-30T00:00:00+00:00",
                        "deaf": False, "mute": False, "flags": 0}
            case ("PUT", "guilds", _, "members", uid, "roles", rid):
                self.need("roles")
                self.member_roles.setdefault(uid, []).append(rid)
                return None
            case ("PATCH", "guilds", _, "roles", rid):
                self.need("roles")
                role = next(r for r in self.roles if r["id"] == rid)
                if role["managed"]:
                    raise Refuse(403, 50013, "Missing Permissions")
                role.update(self.color_of(body))
                self.tell("GUILD_ROLE_UPDATE", {"guild_id": GUILD, "role": role})
                return role
            case ("POST", "guilds", _, "roles"):
                self.need("roles")
                if int(body.get("permissions") or 0) & ~self.base():
                    raise Refuse(403, 50013, "Missing Permissions")
                made = {**self.role(self.new_id(), body["name"], body.get("permissions") or 0, 1), "mentionable": body.get("mentionable", False), **self.color_of(body)}
                self.roles.append(made)
                self.tell("GUILD_ROLE_CREATE", {"guild_id": GUILD, "role": made})
                return made
            case ("DELETE", "guilds", _, "roles", rid):
                self.need("roles")
                self.roles = [r for r in self.roles if r["id"] != rid]
                self.tell("GUILD_ROLE_DELETE", {"guild_id": GUILD, "role_id": rid})
                return None
            case ("GET", "guilds", _, "auto-moderation", "rules"):
                self.need("guild")
                return self.rules
            case ("POST", "guilds", _, "auto-moderation", "rules"):
                self.need("guild")
                limits = {1: 6, 3: 1, 4: 1, 5: 1, 6: 1}
                if sum(r["trigger_type"] == body["trigger_type"] for r in self.rules) >= limits[body["trigger_type"]]:
                    raise Refuse(400, 50035, "Maximum number of rules of this type")
                made = {"exempt_roles": [], "exempt_channels": [], "enabled": False, "trigger_metadata": {}, **body, "id": self.new_id(),
                        "guild_id": GUILD, "creator_id": BOT}
                self.rules.append(made)
                return made
            case ("POST", "interactions", iid, _, "callback"):
                return self.callback(iid, body)
            case ("POST", "webhooks", _, token):
                return self.reply(token, body)
            case ("GET", "webhooks", _, token, "messages", mid):
                return next(m for m in reversed(self.said) if m["token"] == token and mid in ("@original", m["id"]))
            case ("PATCH", "webhooks", _, token, "messages", mid):
                m = next(m for m in reversed(self.said) if m["token"] == token and mid in ("@original", m["id"]))
                m.update(body)
                return m
        if path[0] == "channels" and path[1] not in self.channels:
            raise Refuse(404, 10003, "Unknown Channel")
        channel = self.channels[path[1]]
        match (method, *path[2:]):
            case ("GET",):
                self.need("view", channel)
                return channel
            case ("PATCH",):
                self.need("channels", channel)
                self.lengths(channel["type"], body)
                if body.get("parent_id"):
                    body["parent_id"] = str(body["parent_id"])
                    assert self.channels[body["parent_id"]]["type"] == 4, "a channel can only go in a category"
                for tag in body.get("available_tags") or []:
                    if not tag.get("id"):
                        tag["id"] = self.new_id()
                channel.update(body)
                self.tell("CHANNEL_UPDATE", channel)
                return channel
            case ("DELETE",):
                self.need("channels", channel)
                if channel["id"] in (self.guild["rules_channel_id"], self.guild["public_updates_channel_id"]):
                    raise Refuse(400, 50074, "Cannot delete a channel required for Community guilds")
                del self.channels[channel["id"]]
                self.tell("CHANNEL_DELETE", channel)
                return channel
            case ("PUT", "permissions", oid):
                self.need("roles", channel)
                self.check_overwrites([body])
                rest = [o for o in channel["permission_overwrites"] if o["id"] != oid]
                channel["permission_overwrites"] = rest + [{"id": oid, "type": int(body["type"]), "allow": body["allow"], "deny": body["deny"]}]
                self.tell("CHANNEL_UPDATE", channel)
                return None
            case ("GET", "messages"):
                self.need("view", channel)
                if not self.perms(channel) & P["history"]:
                    return []
                return list(reversed(self.messages[channel["id"]]))[:int(request.query.get("limit", 50))]
            case ("POST", "messages"):
                if channel["type"] == 15:
                    raise Refuse(400, 50008, "Cannot send messages in a non-text channel")
                self.need("send", channel)
                if not 1 <= len(body["content"]) <= 2000:
                    raise Refuse(400, 50035, "Invalid Form Body")
                assert "everyone" not in (body.get("allowed_mentions") or {"parse": ["everyone"]}).get("parse", [])
                return self.add_message(channel["id"], body["content"], BOT)
            case ("GET", "messages", mid):
                self.need("view", channel)
                return self.message(channel, mid)
            case ("PATCH", "messages", mid):
                m = self.message(channel, mid)
                if m["author"]["id"] != BOT:
                    raise Refuse(403, 50005, "Cannot edit a message authored by another user")
                m["content"] = body["content"]
                return m
        raise AssertionError(f"the pretend Discord doesn't know {method} {path}")

    def message(self, channel, mid):
        found = [m for m in self.messages[channel["id"]] if m["id"] == mid]
        if not found:
            raise Refuse(404, 10008, "Unknown Message")
        return found[0]

    def lengths(self, kind, body):
        if "name" in body and not 1 <= len(body["name"]) <= 100 or len(body.get("topic") or "") > (4096 if kind == 15 else 1024) \
                or len(body.get("available_tags") or []) > 20 or any(len(t["name"]) > 20 for t in body.get("available_tags") or []) \
                or not 0 <= (body.get("rate_limit_per_user") or 0) <= 21600:
            raise Refuse(400, 50035, "Invalid Form Body")

    def color_of(self, body):
        colors = body.get("colors") or {"primary_color": body.get("color") or 0, "secondary_color": None, "tertiary_color": None}
        return {"colors": colors, "color": colors["primary_color"]}

    def make_channel(self, body):
        self.need("channels")
        if body.get("parent_id"):
            assert self.channels[str(body["parent_id"])]["type"] == 4, "a channel can only go in a category"
        self.check_overwrites(body.get("permission_overwrites"))
        self.lengths(body["type"], body)
        if body["type"] in (5, 15) and "COMMUNITY" not in self.guild["features"]:
            raise Refuse(400, 50024, "Cannot execute action on this channel type")
        over = [{k: v if k == "type" else str(v) for k, v in o.items()} for o in body.get("permission_overwrites") or []]
        parent = body.get("parent_id")
        cid = self.seed(body["name"], body["type"], parent and str(parent), over, body.get("topic"))
        self.channels[cid]["available_tags"] = [{"id": self.new_id(), "emoji_id": None, "emoji_name": None, **t}
                                                for t in body.get("available_tags") or []]
        self.tell("CHANNEL_CREATE", self.channels[cid])
        return self.channels[cid]

    # ---- what people do in the app
    def reply(self, token, data):
        m = self.add_message("0", data.get("content") or "", BOT)
        assert len(m["content"]) <= 2000, "a reply is over Discord's limit"
        m.update(token=token, flags=data.get("flags", 0), components=data.get("components") or [])
        self.said.append(m)
        return m

    def callback(self, iid, body):
        token, kind, data = f"tok{iid}", body["type"], body.get("data") or {}
        message = None
        if kind == 4:
            message = self.reply(token, data)
        elif kind == 7:
            message = self.said_by_press[iid]
            message.update({k: v for k, v in data.items() if k in ("content", "components")})
        elif kind == 9:
            self.modals.append(data)
        return {"interaction": {"id": iid, "type": 2, "response_message_id": message and message["id"]},
                "resource": {"type": kind, **({"message": message} if message else {})}}

    async def act(self, kind, data, who, message=None):
        iid = self.new_id()
        self.said_by_press = {**getattr(self, "said_by_press", {}), iid: message}
        channel = self.by_name("general", 0) if any(c["name"] == "general" for c in self.channels.values()) else next(iter(self.channels.values()))
        got = {"id": iid, "application_id": BOT, "type": kind, "token": f"tok{iid}", "version": 1, "guild_id": GUILD, "channel_id": channel["id"],
               "channel": channel, "guild": {"id": GUILD, "locale": "en-US", "features": []}, "data": data, "locale": "en-US", "guild_locale": "en-US",
               "entitlements": [], "authorizing_integration_owners": {}, "context": 0, "attachment_size_limit": 10485760,
               "app_permissions": str(self.perms(channel)),
               "member": {"user": user(who, "someone"), "roles": [], "joined_at": "2026-12-30T00:00:00+00:00", "deaf": False, "mute": False,
                          "flags": 0, "permissions": str(EVERYONE)}}
        if message:
            got["message"] = message
        before = len(self.said) + len(self.modals)
        await self.send("INTERACTION_CREATE", got)
        for _ in range(300):
            await asyncio.sleep(0.01)
            if len(self.said) + len(self.modals) > before:
                await asyncio.sleep(0.1)
                break
        return "\n".join(m["content"] for m in self.said if m["token"] == f"tok{iid}")

    async def command(self, name, /, who=OWNER, **options):
        """command("channel add", name="clips") fills in the types from what the bot registered."""
        first, *sub = name.split(" ")
        spec = next(c for c in self.commands[GUILD] if c["name"] == first and c.get("type", 1) == 1)
        inner = next(o for o in spec["options"] if o["name"] == sub[0]) if sub else spec
        types = {o["name"]: o["type"] for o in inner.get("options") or []}
        resolved, given = {"channels": {}, "roles": {}}, []
        for key, value in options.items():
            if types[key] == 7:
                resolved["channels"][value["id"]] = {k: value[k] for k in ("id", "name", "type", "parent_id")} | {"permissions": "0"}
                value = value["id"]
            elif types[key] == 8:
                resolved["roles"][value["id"]] = value
                value = value["id"]
            given.append({"name": key, "type": types[key], "value": value})
        if sub:
            given = [{"name": sub[0], "type": 1, "options": given}]
        return await self.act(2, {"id": spec["id"], "name": first, "type": 1, "options": given, "resolved": resolved, "guild_id": GUILD}, who)

    async def menu(self, name, message, who=OWNER):
        spec = next(c for c in self.commands[GUILD] if c["name"] == name)
        return await self.act(2, {"id": spec["id"], "name": name, "type": 3, "target_id": message["id"], "guild_id": GUILD,
                                  "resolved": {"messages": {message["id"]: message}}}, who)

    def buttons(self):
        m = next(m for m in reversed(self.said) if m["components"])
        return m, {b["label"]: b for b in m["components"][0]["components"]}

    async def press(self, label, who=OWNER):
        m, buttons = self.buttons()
        return await self.act(3, {"custom_id": buttons[label]["custom_id"], "component_type": 2}, who, m)

    async def submit(self, text, who=OWNER):
        modal = self.modals[-1]
        rows = json.loads(json.dumps(modal["components"]))
        for row in rows:
            (row["components"][0] if "components" in row else row["component"])["value"] = text
        return await self.act(5, {"custom_id": modal["custom_id"], "components": rows}, who)

    async def start(self):
        app = web.Application()
        app.router.add_get("/ws", self.gateway)
        app.router.add_get("/ws/", self.gateway)
        app.router.add_route("*", "/api/v10/{rest:.*}", self.rest)
        self.runner = web.AppRunner(app)
        await self.runner.setup()
        site = web.TCPSite(self.runner, "127.0.0.1", 0)
        await site.start()
        self.url = f"http://127.0.0.1:{site._server.sockets[0].getsockname()[1]}"
        return self
