-- Our own rules on top of Path of Building 2's modifier parser.
--
-- PoB turns each line of text on passives, items and jewels into modifiers
-- (Modules/ModParser.lua). Lines it can't read add nothing to the stats. The
-- rules in ext_rules_*.lua read some of those lines, using mechanics PoB
-- already calculates (skill types, conditions, existing stat names).
--
-- A rule is only ever asked about a line PoB couldn't read itself, so it can
-- never change how PoB reads a line. When a later PoB version learns a line,
-- PoB's reading wins and our rule goes quiet; the engine tests flag that rule
-- so it can be removed.
--
-- install() wraps modLib.parseMod. bridge.lua calls it as soon as PoB has
-- loaded Modules/ModTools, before the passive tree is read.

local M = { }

-- line (exact text) -> { kind = "rule" | "info", rule = id }
M.lines = { }
M.rules = { }
M.installed = false

local RULE_FILES = { "ext_rules_tree" }

local function compile(list, source)
	for i, r in ipairs(list) do
		assert(type(r.id) == "string", source .. " rule " .. i .. " has no id")
		assert(r.kind == "rule" or r.kind == "info", source .. " rule " .. r.id .. ": kind must be rule or info")
		r.source = source
		table.insert(M.rules, r)
	end
end

-- The rule for a line, and its modifiers. Lines are matched lower-case and
-- trimmed, like PoB does.
function M.match(line)
	local lower = line:lower():gsub("^%s+", ""):gsub("%s+$", "")
	for _, r in ipairs(M.rules) do
		local caps = { lower:match(r.pattern) }
		if caps[1] ~= nil then
			if r.kind == "info" then
				return r, { }
			end
			local ok, mods = pcall(r.mods, unpack(caps))
			if ok and type(mods) == "table" then
				return r, mods
			end
			ConPrintf("pob_extensions: rule %s failed on %q: %s", r.id, line, tostring(mods))
		end
	end
end

function M.install()
	if M.installed then
		return
	end
	M.installed = true
	for _, name in ipairs(RULE_FILES) do
		compile(require(name), name)
	end
	local pobParse = modLib.parseMod
	modLib.parseMod = function(line, isComb)
		local list, extra = pobParse(line, isComb)
		if list and not extra then
			return list, extra
		end
		local r, mods = M.match(line)
		if not r then
			return list, extra
		end
		M.lines[line] = { kind = r.kind, rule = r.id }
		return copyTable(mods), nil
	end
	-- For tests and the rule report: how PoB alone reads a line.
	M.pobParse = pobParse
end

-- "extension" when one of our rules read the line, "info" when we know it
-- doesn't change any calculated stat, nil otherwise.
function M.status(line)
	if not line or not M.installed then
		return nil
	end
	local e = M.lines[line]
	if not e then
		-- Not parsed yet in this exact form (an item line with its roll
		-- applied, say): ask the rules, if PoB can't read it alone.
		local r = M.match(line)
		if not r then
			return nil
		end
		local list, extra = M.pobParse(line)
		if list and not extra then
			return nil
		end
		e = { kind = r.kind, rule = r.id }
		M.lines[line] = e
	end
	return e.kind == "info" and "info" or "extension"
end

return M
