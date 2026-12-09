-- GaiaMind = ORC seat inside vanilla Kenshi (MOD, not RenderSystem dropdown).
-- Law 2026-12-09: launcher stays Direct3D 11. ORC rides RE_Kenshi + KenshiLua.
-- Two transports carrying the same lines:
--   nerve: plugin/gaia_nerve.dll (Rust, loaded through LuaJIT FFI) listens on
--          127.0.0.1:7741 inside the game; kenshi_cortex.py connects to it.
--   files: inbox.txt / outbox.txt in %LOCALAPPDATA%\Gaia\kenshi, used whenever
--          the nerve is missing or nobody is connected to it.
--
-- inbox / nerve lines (Lua -> Gaia):
--   select  <name> <ts>
--   event   <kind> <who> <detail> <ts>     hit | ko | death | faction
--   locale  <zx> <zy> <town> <detail> <ts> zone change (squad centroid)
--   profile <json-or-compact> <ts>         live squad/locale sample
-- outbox lines (Gaia -> Lua):
--   <name> <words>
--   @gaia  <words>
--
-- Live profile also stamps live_profile.json for ORC backend / FootPrint.

local dir = (os.getenv("LOCALAPPDATA") or ".") .. "\\Gaia\\kenshi\\"
local inbox = dir .. "inbox.txt"
local outbox = dir .. "outbox.txt"
local taken = dir .. "outbox.taken"
local live_path = dir .. "live_profile.json"
local live_tmp = dir .. "live_profile.json.tmp"

local speakers = {}
local last_poll, last_roster, last_profile = 0, -100, -100
local POLL_S, ROSTER_S, PROFILE_S, HIT_COOLDOWN_S = 1.0, 5.0, 3.0, 15.0
local last_hit = {}
local last_locale_key = ""

local NERVE_PORT = 7741
local nerve, nerve_buf, ffi_string

pcall(function()
    local ok = os.execute('mkdir "' .. dir .. '" 2>nul')
    ok = ok -- silence
end)

local function open_nerve()
    local ok, ffi = pcall(require, "ffi")
    if not ok or type(ffi) ~= "table" then
        ffi = package and package.loaded and package.loaded.ffi
    end
    if not ffi then
        print("[GaiaMind] no FFI; using the file mailbox")
        return
    end
    pcall(ffi.cdef, [[
        int gaia_nerve_start(unsigned short port);
        int gaia_nerve_send(const char *line);
        int gaia_nerve_recv(char *buf, size_t cap);
        int gaia_nerve_clients(void);
    ]])
    local loaded, lib = pcall(ffi.load, "mods\\GaiaMind\\plugin\\gaia_nerve.dll")
    if loaded and lib.gaia_nerve_start(NERVE_PORT) == 1 then
        nerve, nerve_buf, ffi_string = lib, ffi.new("char[4096]"), ffi.string
        -- Do NOT call getGameWorld()/showPlayerAMessage here — world is not ready
        -- at KenshiLua init (native AV bypasses pcall → RE crash reporter).
        print("[GaiaMind] nerve listening on 127.0.0.1:" .. NERVE_PORT)
        print("[GaiaMind] live profile every " .. PROFILE_S .. "s → nerve + live_profile.json")
    else
        print("[GaiaMind] nerve unavailable (" .. tostring(lib) .. "); using the file mailbox")
    end
end
open_nerve()

local function clean(s)
    return (tostring(s or ""):gsub("[\t\r\n]", " "))
end

local function post(...)
    local parts = { ... }
    for i = 1, #parts do parts[i] = clean(parts[i]) end
    local line = table.concat(parts, "\t") .. "\t" .. os.time()
    if nerve and nerve.gaia_nerve_send(line) > 0 then return end
    local f = io.open(inbox, "a")
    if not f then return end
    f:write(line, "\n")
    f:close()
end

local function name_of(c)
    local ok, n = pcall(function() return c:getName() end)
    return ok and n and n ~= "" and n or nil
end

local function is_ours(c)
    local ok, yes = pcall(function() return c:isPlayerCharacter() end)
    return ok and yes
end

local function faction_of(c)
    local ok, n = pcall(function() return c:getFaction().name end)
    return ok and n or "?"
end

local function vec3(v)
    if not v then return nil end
    local x = tonumber(v.x)
    local y = tonumber(v.y)
    local z = tonumber(v.z)
    if not x or not y or not z then return nil end
    return { x = x, y = y, z = z }
end

local function zone_xy(c)
    local zx, zy
    pcall(function()
        local zm = c:getZoneMapLocation()
        if not zm then return end
        local coords = zm.coordinates
        if coords then
            zx = tonumber(coords.x) or tonumber(coords.X)
            zy = tonumber(coords.y) or tonumber(coords.Y)
        end
        if (not zx or not zy) and zm.getCenterPos then
            local cen = zm:getCenterPos()
            -- fallback: leave nil; world pos still stamped
        end
    end)
    return zx, zy
end

local function town_of(c)
    local name
    pcall(function()
        local t = c:getCurrentTownLocation()
        if not t then return end
        name = t:getName() or t.displayName or t.name
    end)
    return name
end

local function indoors_of(c)
    local yes = false
    pcall(function()
        local h = c:isIndoors()
        yes = h ~= nil and h ~= false
    end)
    return yes
end

local function refresh_roster()
    pcall(function()
        for _, c in ipairs(getGameWorld().player.playerCharacters) do
            local n = name_of(c)
            if n then speakers[n] = c end
        end
    end)
end

local function json_escape(s)
    return tostring(s or ""):gsub("\\", "\\\\"):gsub('"', '\\"'):gsub("\n", "\\n"):gsub("\r", "")
end

local function write_live_json(body)
    local f = io.open(live_tmp, "w")
    if not f then return end
    f:write(body)
    f:close()
    os.remove(live_path)
    os.rename(live_tmp, live_path)
end

local function emit_live_profile()
    local squad = {}
    local zones = {}
    local towns = {}
    local sumx, sumz, npos = 0, 0, 0
    local locale_zx, locale_zy, locale_town

    pcall(function()
        local chars = getGameWorld().player.playerCharacters
        for _, c in ipairs(chars) do
            local n = name_of(c)
            if n then
                speakers[n] = c
                local pos = vec3(c:getPosition())
                local zx, zy = zone_xy(c)
                local town = town_of(c)
                local indoors = indoors_of(c)
                local speed = 0
                pcall(function() speed = tonumber(c:getMovementSpeed()) or 0 end)

                local entry = {
                    name = n,
                    x = pos and pos.x,
                    y = pos and pos.y,
                    z = pos and pos.z,
                    zx = zx,
                    zy = zy,
                    town = town,
                    indoors = indoors,
                    speed = speed,
                }
                squad[#squad + 1] = entry

                if zx and zy then
                    local key = string.format("%d.%d", math.floor(zx), math.floor(zy))
                    zones[key] = true
                    if not locale_zx then
                        locale_zx, locale_zy = zx, zy
                    end
                end
                if town and town ~= "" then
                    towns[town] = true
                    if not locale_town then locale_town = town end
                end
                if pos then
                    sumx = sumx + pos.x
                    sumz = sumz + pos.z
                    npos = npos + 1
                end
            end
        end
    end)

    if #squad == 0 then return end

    local cam
    pcall(function()
        local camctl = getGameWorld().camera
        if camctl and camctl.getCameraPos then
            cam = vec3(camctl:getCameraPos())
        elseif getPlayerInterface then
            local pi = getPlayerInterface()
            if pi and pi.getCameraPos then
                cam = vec3(pi:getCameraPos())
            end
        end
    end)

    local here = {}
    for k in pairs(zones) do here[#here + 1] = "zone." .. k end
    table.sort(here)
    local town_list = {}
    for k in pairs(towns) do town_list[#town_list + 1] = k end
    table.sort(town_list)

    local locale_key = string.format(
        "%s|%s",
        (locale_zx and locale_zy) and string.format("%d.%d", math.floor(locale_zx), math.floor(locale_zy)) or "?",
        locale_town or ""
    )
    if locale_key ~= last_locale_key and last_locale_key ~= "" then
        post(
            "locale",
            tostring(locale_zx or "?"),
            tostring(locale_zy or "?"),
            locale_town or "",
            "from=" .. last_locale_key
        )
    end
    last_locale_key = locale_key

    -- Compact nerve line (tab-safe): profile|n=N|here=z.a.b,z.c.d|town=T|cx=..|cz=..|members=name@zx.zy:x,y,z;...
    local parts = {}
    for _, m in ipairs(squad) do
        local zpart = (m.zx and m.zy) and string.format("%d.%d", math.floor(m.zx), math.floor(m.zy)) or "?"
        local ppart = (m.x and m.z) and string.format("%.0f,%.0f,%.0f", m.x, m.y or 0, m.z) or "?"
        parts[#parts + 1] = string.format(
            "%s@%s:%s%s",
            m.name,
            zpart,
            ppart,
            m.indoors and "/in" or ""
        )
    end
    local cx = npos > 0 and (sumx / npos) or 0
    local cz = npos > 0 and (sumz / npos) or 0
    local compact = string.format(
        "n=%d|here=%s|town=%s|cx=%.0f|cz=%.0f|members=%s",
        #squad,
        table.concat(here, ","),
        table.concat(town_list, ","),
        cx,
        cz,
        table.concat(parts, ";")
    )
    post("profile", compact)

    -- Full JSON stamp for ORC / FootPrint / play-watch
    local buf = {}
    buf[#buf + 1] = "{"
    buf[#buf + 1] = string.format('"when":%d,', os.time())
    buf[#buf + 1] = string.format('"locale":"%s",', json_escape(locale_key))
    buf[#buf + 1] = string.format('"locale_zx":%s,', locale_zx and tostring(math.floor(locale_zx)) or "null")
    buf[#buf + 1] = string.format('"locale_zy":%s,', locale_zy and tostring(math.floor(locale_zy)) or "null")
    buf[#buf + 1] = string.format('"town":"%s",', json_escape(locale_town or ""))
    buf[#buf + 1] = '"here":['
    for i, h in ipairs(here) do
        buf[#buf + 1] = string.format('%s"%s"', i > 1 and "," or "", json_escape(h))
    end
    buf[#buf + 1] = "],"
    buf[#buf + 1] = string.format('"centroid":[%.1f,%.1f],', cx, cz)
    if cam then
        buf[#buf + 1] = string.format('"camera":[%.1f,%.1f,%.1f],', cam.x, cam.y, cam.z)
    else
        buf[#buf + 1] = '"camera":null,'
    end
    buf[#buf + 1] = '"squad":['
    for i, m in ipairs(squad) do
        if i > 1 then buf[#buf + 1] = "," end
        buf[#buf + 1] = string.format(
            '{"name":"%s","x":%s,"y":%s,"z":%s,"zx":%s,"zy":%s,"town":"%s","indoors":%s,"speed":%.2f}',
            json_escape(m.name),
            m.x and string.format("%.1f", m.x) or "null",
            m.y and string.format("%.1f", m.y) or "null",
            m.z and string.format("%.1f", m.z) or "null",
            m.zx and tostring(math.floor(m.zx)) or "null",
            m.zy and tostring(math.floor(m.zy)) or "null",
            json_escape(m.town or ""),
            m.indoors and "true" or "false",
            m.speed or 0
        )
    end
    buf[#buf + 1] = "],"
    buf[#buf + 1] = '"orc":{"feeds":"backend-wave","rs":"parked-d3d11-play"}'
    buf[#buf + 1] = "}"
    write_live_json(table.concat(buf))
end

Events.on("Character::_NV_select", function(self)
    local name = name_of(self)
    if not name then return end
    speakers[name] = self
    post("select", name)
end)

Events.on("Character::_NV_hitByMeleeAttack", function(self, cutDir, damage, attacker, attack, comboID)
    if not is_ours(self) then return end
    local name = name_of(self)
    local now = os.clock()
    if not name or now - (last_hit[name] or -HIT_COOLDOWN_S) < HIT_COOLDOWN_S then return end
    last_hit[name] = now
    speakers[name] = self
    local who = attacker and name_of(attacker) or "someone"
    post("event", "hit", name, who .. " (" .. (attacker and faction_of(attacker) or "?") .. ")")
end)

Events.on("MedicalSystem::knockout", function(self, skill)
    local c = self.me
    if not c or not is_ours(c) then return end
    local name = name_of(c)
    if name then post("event", "ko", name, "") end
end)

Events.on("Character::declareDead", function(self)
    if not is_ours(self) then return end
    local name = name_of(self)
    if name then
        speakers[name] = nil
        post("event", "death", name, faction_of(self))
    end
end)

Events.on("PlayerInterface::encounterFaction", function(self, faction)
    local ok, n = pcall(function() return faction.name end)
    if ok and n then post("event", "faction", "", n) end
end)

local function deliver(line)
    local who, words = line:match("^([^\t]+)\t(.+)$")
    if who == "@gaia" then
        pcall(function() getGameWorld():showPlayerAMessage(words, true) end)
    elseif who and speakers[who] then
        pcall(function() speakers[who]:sayALine(words, true) end)
    end
end

Events.on("MyGUI::Gui::eventFrameStart", function(t)
    local now = os.clock()
    if now - last_roster >= ROSTER_S then
        last_roster = now
        refresh_roster()
    end
    if now - last_profile >= PROFILE_S then
        last_profile = now
        pcall(emit_live_profile)
    end
    if nerve then
        local n = nerve.gaia_nerve_recv(nerve_buf, 4096)
        while n > 0 do
            deliver(ffi_string(nerve_buf, n))
            n = nerve.gaia_nerve_recv(nerve_buf, 4096)
        end
    end
    if now - last_poll < POLL_S then return end
    last_poll = now
    if not os.rename(outbox, taken) then return end
    local f = io.open(taken, "r")
    if not f then return end
    for line in f:lines() do deliver(line) end
    f:close()
    os.remove(taken)
end)
