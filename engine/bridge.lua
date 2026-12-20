-- engine/bridge.lua
--
-- Runs Path of Building 2 headless and serves requests as JSON lines:
-- one JSON object per line on stdin, one JSON object per line on stdout.
-- Based on PoB's src/HeadlessWrapper.lua, which installed releases don't ship.
--
-- It is started by pob-engine-host (crates/engine-host) with the working
-- directory set to <pob2>/src, and with LuaJIT's package.path covering
-- engine/lua and <pob2>/runtime/lua.
--
-- Protocol (see crates/engine/src/protocol.rs for the typed version):
--   startup  -> {"event":"ready","pob_version":"0.25.0","bridge_version":1,"game_version":"1_0"}
--   request  <- {"id":1,"cmd":"load_build","pob_code":"..."}   (or "pob_xml")
--   response -> {"id":1,"ok":true,"result":{...}}  or  {"id":1,"ok":false,"error":"..."}
-- Commands: ping, load_build, calculate, export_pob_code, quit.
--
-- This process never touches the game: no memory access, no network (PoB's
-- HTTP module is stubbed out below), no game input. It only calculates.

local BRIDGE_VERSION = 1

-- stdout carries the protocol, so everything PoB prints goes to stderr.
local protocolOut = io.stdout
local stderr = io.stderr
function print(...)
	local parts = { }
	for i = 1, select("#", ...) do
		parts[#parts + 1] = tostring((select(i, ...)))
	end
	stderr:write(table.concat(parts, "\t"), "\n")
end

local json = require("dkjson")

local function send(obj)
	protocolOut:write(json.encode(obj), "\n")
	protocolOut:flush()
end

-- PoB files start with a `#@` header line that SimpleGraphic skips. LuaJIT
-- builds from late 2026 read a leading `#` as a line-number directive and
-- reject it, so blank that line out ourselves (keeping line numbers intact).
local rawLoadfile = loadfile
function loadfile(name, ...)
	if name == nil then
		return rawLoadfile(name, ...)
	end
	local f, openErr = io.open(name, "rb")
	if not f then
		return nil, "cannot open " .. tostring(name) .. ": " .. tostring(openErr)
	end
	local text = f:read("*a")
	f:close()
	if text:sub(1, 1) == "#" then
		text = text:gsub("^[^\n]*", "", 1)
	end
	return load(text, "@" .. name)
end
function dofile(name)
	local func, err = loadfile(name)
	if not func then
		error(err, 2)
	end
	return func()
end

---------------------------------------------------------------------------
-- Headless SimpleGraphic environment (mirrors HeadlessWrapper.lua)
---------------------------------------------------------------------------

dofile("_SimpleGraphic.def.lua")

-- Which engine this is. Stable is Path of Building 2 exactly as its
-- community released it; our own calculations (the rules in
-- engine/lua/pob_extensions.lua) run on Beta only. The app passes
-- POB_ENGINE_CHANNEL (crates/engine/src/process.rs).
local engineChannel = (os.getenv("POB_ENGINE_CHANNEL") or "beta"):lower()
local ownRules = engineChannel ~= "stable"

-- Our own modifier rules go in right after PoB defines its modifier parser,
-- so the passive tree, items and jewels are all read with them.
local pobExtensions = require("pob_extensions")
local rawLoadModule = LoadModule
function LoadModule(name, ...)
	if ownRules and (name == "Modules/ModTools" or name == "Modules/ModTools.lua") then
		local results = { rawLoadModule(name, ...) }
		pobExtensions.install()
		return unpack(results)
	end
	return rawLoadModule(name, ...)
end

function GetVirtualScreenSize()
	return 1920, 1080
end

-- Real compression from the host (PoB's headless stubs return "").
if __host_inflate then
	function Inflate(data)
		return __host_inflate(data)
	end
end
if __host_deflate then
	function Deflate(data)
		return __host_deflate(data)
	end
end

local clockStart = os.clock()
function GetTime()
	return math.floor((os.clock() - clockStart) * 1000)
end

__callbackTable__ = { }
function runCallback(name, ...)
	if __callbackTable__[name] then
		return __callbackTable__[name](...)
	elseif __mainObject__ and __mainObject__[name] then
		return __mainObject__[name](__mainObject__, ...)
	end
end

-- No network from the engine: stub PoB's curl binding and its updater's zip
-- library, which are native modules we don't ship.
local realRequire = require
function require(name)
	if name == "lcurl.safe" or name == "lzip" or name == "socket" then
		return nil
	end
	return realRequire(name)
end

-- Keep PoB's settings file out of the PoB source folder's root.
function GetUserPath()
	return ""
end

-- The luajit command-line tool sets `arg`; PoB reads it to look for a build
-- file passed on the command line. We never pass one.
arg = arg or { }

local startOk, startErr = pcall(function()
	dofile("Launch.lua")
	-- Use the shipped ModCache (only CI runs skip it).
	__mainObject__.continuousIntegrationMode = false
	runCallback("OnInit")
	runCallback("OnFrame")
end)

local function fatal(msg)
	send({ event = "fatal", error = tostring(msg) })
	os.exit(1)
end

if not startOk then
	fatal("PoB failed to start: " .. tostring(startErr))
end
if __mainObject__.promptMsg then
	fatal("PoB failed to start: " .. StripEscapes(tostring(__mainObject__.promptMsg)))
end

local main = __mainObject__.main
local build = main.modes["BUILD"]

---------------------------------------------------------------------------
-- Helpers
---------------------------------------------------------------------------

local function decodePobCode(code)
	code = code:gsub("%s", "")
	-- Accept the URL-safe alphabet PoB uses as well as standard base64.
	local b64 = code:gsub("-", "+"):gsub("_", "/")
	local raw = common.base64.decode(b64)
	if not raw or raw == "" then
		return nil, "that doesn't look like a PoB code (base64 decode failed)"
	end
	local xmlText = Inflate(raw)
	if not xmlText or xmlText == "" then
		return nil, "that doesn't look like a PoB code (decompression failed)"
	end
	return xmlText
end

-- Path of Building for PoE 1 codes look just like PoE 2 ones (same base64 +
-- zlib + XML), and build sites such as poe.ninja list both games. PoB2 can't
-- load them: different classes, tree, gems and items. Spot them up front so
-- the user gets a plain answer instead of "PoB couldn't load this build".
-- PoE 1 PoB writes targetVersion="3_0" and treeVersion="3_xx"; PoB2 writes
-- targetVersion="0_1" and treeVersion="0_x"/"1_x".
local function poe1BuildMessage(xmlText)
	local head = xmlText:sub(1, 4096)
	local buildTag = head:match("<Build%s[^>]*>")
	local target = buildTag and buildTag:match('targetVersion="([^"]*)"')
	local tree = xmlText:match('<Spec%s[^>]-treeVersion="([^"]*)"')
	local isPoe1 = (target and target:match("^[23]_")) or (not target and tree and tree:match("^[23]_"))
	if not isPoe1 then
		return nil
	end
	local what = ""
	local class = buildTag and (buildTag:match('ascendClassName="([^"]*)"') or buildTag:match('className="([^"]*)"'))
	if class and class ~= "" and class ~= "None" then
		what = " (" .. class .. (tree and (", passive tree " .. tree:gsub("_", ".")) or "") .. ")"
	end
	return "This is a Path of Exile 1 build" .. what .. ". This app plans Path of Exile 2 builds only, "
		.. "and a PoE 1 build can't be converted: the classes, passive tree, gems and items are different. "
		.. "On poe.ninja, open the Path of Exile 2 builds and copy the code from there."
end

local function encodePobCode(xmlText)
	local packed = Deflate(xmlText)
	return (common.base64.encode(packed):gsub("+", "-"):gsub("/", "_"))
end

local function isLoaded()
	return main.modes["BUILD"] and main.mode == "BUILD" and build.calcsTab and build.calcsTab.mainOutput ~= nil
end

-- Raw numbers the app uses directly (diffs, overlay). Missing keys are omitted.
local STAT_KEYS = {
	"Life", "LifeUnreserved", "EnergyShield", "Mana", "ManaUnreserved", "Spirit", "SpiritUnreserved",
	"Ward", "Armour", "Evasion", "BlockChance", "SpellBlockChance",
	"FireResist", "ColdResist", "LightningResist", "ChaosResist",
	"FireResistOverCap", "ColdResistOverCap", "LightningResistOverCap", "ChaosResistOverCap",
	"TotalEHP", "PhysicalMaximumHitTaken", "FireMaximumHitTaken", "ColdMaximumHitTaken",
	"LightningMaximumHitTaken", "ChaosMaximumHitTaken",
	"TotalDPS", "TotalDotDPS", "CombinedDPS", "FullDPS", "AverageHit", "Speed", "CritChance", "CritMultiplier",
	"HitChance", "Str", "Dex", "Int", "MovementSpeedMod",
	"PhysicalDamageReduction", "EvadeChance", "MeleeEvadeChance", "DeflectChance",
	"LifeRegenRecovery", "EnergyShieldRegenRecovery", "ManaRegenRecovery",
}

local function collectStats()
	local out = build.calcsTab.mainOutput or { }
	local stats = { }
	for _, key in ipairs(STAT_KEYS) do
		local v = out[key]
		if type(v) == "number" and v == v and v ~= math.huge and v ~= -math.huge then
			stats[key] = v
		end
	end
	return stats
end

-- The same lines PoB shows in its sidebar, with colour codes removed.
local function collectSidebar()
	local lines = { }
	local list = build.controls and build.controls.statBox and build.controls.statBox.list or { }
	for i, line in ipairs(list) do
		local label = line[1] and StripEscapes(line[1]) or nil
		local value = line[2] and StripEscapes(line[2]) or nil
		if label and label ~= "" then
			label = label:gsub(":%s*$", "")
			-- `line` = the sidebar line to ask stat_breakdown about;
			-- `stat` = PoB's breakdown key (usually the output name).
			lines[#lines + 1] = { label = label, value = value, line = line.breakdown and i or nil,
				stat = type(line.breakdown) == "string" and line.breakdown or nil }
		elseif not label and not value then
			lines[#lines + 1] = { separator = true }
		end
	end
	return lines
end

local function buildSummary()
	local player = build.calcsTab.mainEnv and build.calcsTab.mainEnv.player
	local mainSkill
	local skill = player and player.mainSkill
	if skill and skill.activeEffect and skill.activeEffect.grantedEffect then
		local effect = skill.activeEffect.grantedEffect
		local group = skill.socketGroup
		-- PoB falls back to a default attack (Punch, weapon swings) when no skill
		-- is picked; that isn't a choice the player made, so leave it out.
		local isDefault = effect.id == "MeleeUnarmedPlayer" or (group and group.source == "Default Attack")
		if not isDefault then
			mainSkill = effect.name
		end
	end
	return {
		name = build.buildName,
		class = build.spec and build.spec.curClassName or nil,
		ascendancy = build.spec and build.spec.curAscendClassName ~= "None" and build.spec.curAscendClassName or nil,
		level = build.characterLevel,
		tree_version = build.spec and build.spec.treeVersion or nil,
		main_skill = mainSkill,
	}
end

-- The character level follows the allocated passives, counting only the
-- points that levels give: one per level after level 1. Quest rewards
-- (+2 passive points each, 24 in all), weapon set points shared between sets
-- and "+N passive skill points" from items don't raise it. A quest's points
-- count once the character is at that quest's area level, so the level is
-- the lowest at which levels plus quests reached so far pay for the passives.
-- PoB's own Auto level is off: it counts an act's quest points as level
-- points until the next act.
local function questPointsBy(level)
	local points = 0
	if data.questRewards then
		for _, quest in ipairs(data.questRewards) do
			if quest.questPoints and (quest.AreaLevel or 0) <= level then
				points = points + quest.questPoints
			end
		end
		return points
	end
	-- Newer PoB2 (dev after v0.26.0) dropped its quest list and keeps only
	-- a per-act table: {level = act area level, questPoints = points so far}.
	local b = main.modes["BUILD"] or build
	for _, act in ipairs(b and b.acts or { }) do
		if act.level <= level then points = math.max(points, act.questPoints) end
	end
	return points
end

local function levelForPassives(b)
	local used, _, _, _, set1, set2, set3 = b.spec:CountAllocNodes()
	-- A node taken in each weapon set is paid for once, like PoB counts it.
	local shared = set1 + set2 + set3 - math.max(set1, set2, set3)
	local extra = b.calcsTab and b.calcsTab.mainOutput and b.calcsTab.mainOutput.ExtraPoints or 0
	local points = used - shared - extra
	for level = 1, 100 do
		if level - 1 + questPointsBy(level) >= points then
			return level
		end
	end
	return 100
end

local function autoLevel()
	build = main.modes["BUILD"] or build
	if not build or not build.spec then return end
	build.characterLevelAutoMode = false
	if build.controls.levelScalingButton then
		build.controls.levelScalingButton.label = "Manual"
	end
	build.buildFlag = true
	runCallback("OnFrame")
	-- Twice at most: "+N passive points" mods are known after a calculation.
	for _ = 1, 2 do
		local level = levelForPassives(build)
		if level == build.characterLevel then break end
		build.characterLevel = level
		if build.controls.characterLevel then
			build.controls.characterLevel:SetText(level)
		end
		build.configTab:BuildModList()
		build.buildFlag = true
		runCallback("OnFrame")
	end
end

local function calcResult()
	-- Editing commands may open a new build (SetMode); always use the live one.
	build = main.modes["BUILD"] or build
	-- One frame lets PoB finish any pending recalculation and refresh the sidebar.
	runCallback("OnFrame")
	return {
		build = buildSummary(),
		stats = collectStats(),
		sidebar = collectSidebar(),
	}
end

---------------------------------------------------------------------------
-- Commands
---------------------------------------------------------------------------

local commands = { }

function commands.ping()
	return { pong = true }
end

function commands.load_build(req)
	local xmlText = req.pob_xml
	if not xmlText then
		if type(req.pob_code) ~= "string" or req.pob_code == "" then
			error({ msg = "load_build needs pob_code or pob_xml" })
		end
		local err
		xmlText, err = decodePobCode(req.pob_code)
		if not xmlText then
			error({ msg = err })
		end
	end
	local poe1 = poe1BuildMessage(xmlText)
	if poe1 then
		error({ msg = poe1 })
	end
	main.promptMsg = nil
	main:SetMode("BUILD", false, req.name or "Imported build", xmlText)
	runCallback("OnFrame")
	if main.promptMsg then
		local msg = StripEscapes(tostring(main.promptMsg))
		main.promptMsg = nil
		error({ msg = "PoB couldn't load this build: " .. msg })
	end
	build = main.modes["BUILD"]
	if not isLoaded() then
		error({ msg = "PoB couldn't load this build" })
	end
	autoLevel()
	return calcResult()
end

function commands.calculate()
	if not isLoaded() then
		error({ msg = "no build loaded; send load_build first" })
	end
	return calcResult()
end

function commands.export_pob_code()
	if not isLoaded() then
		error({ msg = "no build loaded; send load_build first" })
	end
	local xmlText = build:SaveDB("code")
	return { pob_code = encodePobCode(xmlText), pob_xml = xmlText }
end

function commands.new_build()
	main:SetMode("BUILD", false, "New build")
	runCallback("OnFrame")
	build = main.modes["BUILD"]
	autoLevel()
	return calcResult()
end

-- Build editor commands (tree, class, gems, items): engine/lua/bridge_editor.lua
require("bridge_editor")({
	commands = commands,
	build = function() return main.modes["BUILD"] or build end,
	calcResult = calcResult,
	autoLevel = autoLevel,
	stat_keys = STAT_KEYS,
})

---------------------------------------------------------------------------
-- Main loop
---------------------------------------------------------------------------

-- Dev scripts (engine/tests/make_fixture.lua) load this file for the setup
-- above and then drive PoB themselves.
-- Our modifier rules (engine/lua/pob_extensions.lua): for each rule, whether
-- it reads its example line, and whether PoB now reads that line itself (then
-- the rule is no longer needed).
function commands.extension_rules()
	local rules = { }
	for _, r in ipairs(pobExtensions.rules) do
		local entry = { id = r.id, kind = r.kind, source = r.source, example = r.example }
		if r.example then
			local list, extra = pobExtensions.pobParse(r.example)
			entry.pob_reads = (list and not extra) and true or false
			local matched, mods = pobExtensions.match(r.example)
			entry.matches = matched == r
			local texts = { }
			for _, m in ipairs(matched == r and mods or { }) do
				table.insert(texts, modLib.formatMod(m))
			end
			entry.mods = texts
			local full, fullExtra = modLib.parseMod(r.example)
			entry.read = (full and not fullExtra) and true or false
		end
		table.insert(rules, entry)
	end
	-- own_rules: false on Stable, where none of our rules run.
	return { rules = rules, own_rules = ownRules }
end

if __bridge_library then
	return { main = main, build = function() return build end, commands = commands, send = send, encodePobCode = encodePobCode, decodePobCode = decodePobCode }
end

-- game_version: the newest passive tree (game patch) this PoB knows, e.g. "1_0".
send({ event = "ready", pob_version = launch.versionNumber, bridge_version = BRIDGE_VERSION, game_version = latestTreeVersion })

for line in io.stdin:lines() do
	if line:match("%S") then
		local req, _, decodeErr = json.decode(line)
		if type(req) ~= "table" then
			send({ ok = false, error = "invalid JSON request: " .. tostring(decodeErr) })
		elseif req.cmd == "quit" then
			send({ id = req.id, ok = true, result = { } })
			break
		else
			local handler = commands[req.cmd]
			if not handler then
				send({ id = req.id, ok = false, error = "unknown command: " .. tostring(req.cmd) })
			else
				local ok, result = xpcall(handler, function(e)
					if type(e) == "table" and e.msg then
						return e
					end
					return { msg = tostring(e), trace = debug.traceback() }
				end, req)
				if ok then
					send({ id = req.id, ok = true, result = result })
				else
					if result.trace then
						stderr:write(result.trace, "\n")
					end
					send({ id = req.id, ok = false, error = result.msg })
				end
			end
		end
	end
end
