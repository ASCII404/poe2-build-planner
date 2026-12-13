-- Rules for passive tree lines that Path of Building 2 can't read yet.
-- Loaded by pob_extensions.lua; only asked about lines PoB itself leaves out.
--
-- Each rule:
--   id      unique name, used in tests and the rule report
--   pattern Lua pattern for the whole line, lower-case (like PoB's own)
--   kind    "rule": mods(captures...) returns PoB modifiers
--           "info": the line changes nothing PoB calculates (pickup range,
--                   choosing a reward, ...); it's read as "no modifiers"
--   example a line from the game's passive tree, checked by the engine tests
--   older_pob_reads  true when the Stable PoB2 reads the line itself and
--           only the newer Beta PoB2 lost it (the tests allow that on Stable)
--
-- Only map lines onto mechanics PoB already calculates. When a line needs a
-- mechanic PoB doesn't have (Archon, Glory, Shades, Remnants, Slow
-- Magnitude, ...), leave it out: a wrong number is worse than "not in stats".

local mod = modLib.createMod
local function flag(name, ...)
	return mod(name, "FLAG", true, ...)
end

-- "increased" -> +n, "reduced" -> -n
local function signed(num, word)
	num = tonumber(num)
	return (word == "reduced" or word == "less") and -num or num
end

local function skillType(t)
	return { type = "SkillType", skillType = t }
end

local EMPOWERED = { type = "Condition", var = "Empowered" }
local ENEMY_PINNED = { type = "ActorCondition", actor = "enemy", var = "Pinned" }

return {
	-- Fragment skills (SkillType.Fragment)
	{
		id = "fragment_damage", kind = "rule",
		pattern = "^fragment skills deal (%d+)%% (%a+) damage$",
		example = "Fragment Skills deal 10% increased Damage",
		mods = function(n, w) return { mod("Damage", "INC", signed(n, w), skillType(SkillType.Fragment)) } end,
	},
	{
		id = "fragment_area", kind = "rule",
		pattern = "^fragment skills have (%d+)%% (%a+) area of effect$",
		example = "Fragment Skills have 8% increased Area of Effect",
		mods = function(n, w) return { mod("AreaOfEffect", "INC", signed(n, w), skillType(SkillType.Fragment)) } end,
	},
	{
		id = "fragment_freeze_buildup", kind = "rule",
		pattern = "^fragment skills have (%d+)%% (%a+) freeze buildup$",
		example = "Fragment Skills have 15% increased Freeze Buildup",
		mods = function(n, w) return { mod("EnemyFreezeBuildup", "INC", signed(n, w), skillType(SkillType.Fragment)) } end,
	},
	{
		id = "fragment_projectiles", kind = "rule",
		pattern = "^fragment skills fire (%d+) additional projectiles?$",
		example = "Fragment Skills fire 1 additional Projectiles",
		mods = function(n) return { mod("ProjectileCount", "BASE", tonumber(n), skillType(SkillType.Fragment)) } end,
	},

	-- Skills that create Fissures (SkillType.CreatesFissure)
	{
		id = "fissure_damage", kind = "rule",
		pattern = "^skills which create fissures deal (%d+)%% (%a+) damage$",
		example = "Skills which create Fissures deal 12% increased Damage",
		mods = function(n, w) return { mod("Damage", "INC", signed(n, w), skillType(SkillType.CreatesFissure)) } end,
	},
	{
		id = "fissure_duration", kind = "rule",
		pattern = "^skills which create fissures have (%d+)%% (%a+) duration$",
		example = "Skills which create Fissures have 10% increased Duration",
		mods = function(n, w) return { mod("Duration", "INC", signed(n, w), skillType(SkillType.CreatesFissure)) } end,
	},

	-- Sand Disks (SkillType.CreatesSandDisk)
	{
		id = "sand_disk_area", kind = "rule",
		pattern = "^sand disks have (%d+)%% (%a+) area of effect$",
		example = "Sand Disks have 6% increased Area of Effect",
		mods = function(n, w) return { mod("AreaOfEffect", "INC", signed(n, w), skillType(SkillType.CreatesSandDisk)) } end,
	},

	-- Sealed skills: PoB already reads "SealGainFrequency" from Unleash.
	{
		id = "seal_gain_frequency", kind = "rule",
		pattern = "^sealed skills have (%d+)%% (%a+) seal gain frequency$",
		example = "Sealed Skills have 10% increased Seal gain frequency",
		mods = function(n, w) return { mod("SealGainFrequency", "INC", signed(n, w), skillType(SkillType.HasSeals)) } end,
	},

	-- Invocation spells
	{
		id = "invocation_crit_damage", kind = "rule",
		pattern = "^invocation spells have (%d+)%% (%a+) critical damage bonus$",
		example = "Invocation Spells have 20% increased Critical Damage Bonus",
		mods = function(n, w) return { mod("CritMultiplier", "INC", signed(n, w), nil, ModFlag.Spell, 0, skillType(SkillType.Invocation)) } end,
	},

	-- Empowered attacks: PoB's "Are you Empowered?" condition
	{
		id = "empowered_gain_as_extra", kind = "rule",
		pattern = "^empowered attacks gain (%d+)%% of (%a*) ?damage as extra (%a+) damage$",
		example = "Empowered Attacks Gain 16% of Damage as Extra Cold Damage",
		mods = function(n, from, to)
			local name = (from ~= "" and (from:gsub("^%l", string.upper)) or "") .. "DamageGainAs" .. to:gsub("^%l", string.upper)
			return { mod(name, "BASE", tonumber(n), nil, ModFlag.Attack, 0, EMPOWERED) }
		end,
	},
	{
		id = "empowered_stun_buildup", kind = "rule",
		pattern = "^empowered attacks have (%d+)%% (%a+) stun buildup$",
		example = "Empowered Attacks have 50% increased Stun Buildup",
		mods = function(n, w) return { mod("EnemyHeavyStunBuildup", "INC", signed(n, w), nil, ModFlag.Attack, 0, EMPOWERED) } end,
	},

	-- Impale
	{
		id = "max_impales", kind = "rule",
		pattern = "^you can apply %+(%d+) maximum impales on targets$",
		example = "You can apply +2 Maximum Impales on targets",
		mods = function(n) return { mod("ImpaleStacksMax", "BASE", tonumber(n)) } end,
	},
	{
		id = "impale_magnitude_vs_pinned", kind = "rule",
		pattern = "^impales inflicted on targets pinned by you have (%d+)%% (%a+) magnitude$",
		example = "Impales inflicted on targets Pinned by you have 50% increased Magnitude",
		mods = function(n, w) return { mod("ImpaleEffect", "INC", signed(n, w), ENEMY_PINNED) } end,
	},

	{
		id = "impale_magnitude", kind = "rule",
		pattern = "^(%d+)%% (%a+) impale magnitude$",
		example = "12% increased Impale Magnitude",
		mods = function(n, w) return { mod("ImpaleEffect", "INC", signed(n, w)) } end,
	},

	-- Totems
	{
		id = "totem_mana_cost_efficiency", kind = "rule",
		pattern = "^(%d+)%% (%a+) mana cost efficiency of skills used by totems$",
		example = "12% increased Mana Cost Efficiency of Skills used by Totems",
		mods = function(n, w) return { mod("ManaCostEfficiency", "INC", signed(n, w), nil, 0, KeywordFlag.Totem) } end,
	},
	{
		id = "totem_cost_efficiency", kind = "rule",
		pattern = "^(%d+)%% (%a+) cost efficiency of skills used by totems$",
		example = "50% increased Cost Efficiency of Skills used by Totems",
		mods = function(n, w) return { mod("CostEfficiency", "INC", signed(n, w), nil, 0, KeywordFlag.Totem) } end,
	},
	{
		id = "totem_max_elemental_res", kind = "rule",
		pattern = "^%+(%d+)%% to maximum elemental resistances while you have a totem$",
		example = "+1% to Maximum Elemental Resistances while you have a Totem",
		mods = function(n) return { mod("ElementalResistMax", "BASE", tonumber(n), { type = "Condition", var = "HaveTotem" }) } end,
	},

	-- Other skill groups
	{
		id = "channelling_mana_cost_efficiency", kind = "rule",
		pattern = "^(%d+)%% (%a+) mana cost efficiency of channelling skills$",
		example = "25% increased Mana Cost Efficiency of Channelling Skills",
		mods = function(n, w) return { mod("ManaCostEfficiency", "INC", signed(n, w), skillType(SkillType.Channel)) } end,
	},
	{
		id = "plant_duration", kind = "rule",
		pattern = "^(%d+)%% (%a+) skill effect duration for plant skills$",
		example = "20% increased Skill Effect Duration for Plant Skills",
		mods = function(n, w) return { mod("Duration", "INC", signed(n, w), skillType(SkillType.Plant)) } end,
	},
	{
		id = "trap_limit", kind = "rule",
		pattern = "^%+(%d+) to trap limit$",
		example = "+1 to Trap Limit",
		mods = function(n) return { mod("ActiveTrapLimit", "BASE", tonumber(n)) } end,
	},
	{
		id = "empowered_freeze_buildup", kind = "rule",
		pattern = "^(%d+)%% (%a+) freeze buildup with empowered attacks$",
		example = "20% increased Freeze Buildup with Empowered Attacks",
		mods = function(n, w) return { mod("EnemyFreezeBuildup", "INC", signed(n, w), nil, ModFlag.Attack, 0, EMPOWERED) } end,
	},

	-- Ailments on you
	{
		id = "unaffected_by_bleeding", kind = "rule",
		pattern = "^unaffected by bleeding$",
		example = "Unaffected by Bleeding",
		mods = function() return { mod("SelfBleedEffect", "MORE", -100) } end,
	},

	-- Rage
	{
		id = "rage_minion_attack_speed", kind = "rule",
		pattern = "^every (%a+) rage also grants you (%d+)%% (%a+) minion attack speed$",
		example = "Every five Rage also grants you 2% increased Minion Attack Speed",
		mods = function(every, n, w)
			local words = { one = 1, two = 2, three = 3, four = 4, five = 5, ten = 10 }
			local div = words[every] or tonumber(every)
			if not div then return nil end
			return { mod("MinionModifier", "LIST", { mod = mod("Speed", "INC", signed(n, w), nil, ModFlag.Attack) },
				{ type = "Multiplier", var = "Rage", div = div }) }
		end,
	},

	-- Lines that change nothing PoB calculates.
	{
		id = "remnant_pickup_range", kind = "info",
		pattern = "^remnants can be collected from (%d+)%% further away$",
		example = "Remnants can be collected from 20% further away",
	},
	{
		id = "warband_choice", kind = "info",
		pattern = "^select a warband to reveal new passive skills$",
		example = "Select a Warband to reveal new Passive Skills",
	},
	{
		id = "culture_choice", kind = "info",
		pattern = "^choose a culture from which to learn and unlock passive benefits$",
		example = "Choose a culture from which to learn and unlock passive benefits",
	},
	{
		id = "remove_ailment_on_flask", kind = "info",
		pattern = "^remove [%a ]+ on you when you use a %a+ flask$",
		example = "Remove Ignite on you when you use a Mana Flask",
	},
	{
		id = "remove_ailment_from_you_on_flask", kind = "info",
		pattern = "^remove [%a ]+ from you when you use a %a+ flask$",
		example = "Remove Corrupted Blood from you when you use a Life Flask",
	},
	-- Beta PoB2 renamed Darkness to Nightguard (PoE2 1.0), but three tree
	-- nodes still say "Maximum Darkness", so Beta stopped counting them.
	-- Stable PoB2 still reads them as Darkness itself.
	{
		id = "maximum_darkness_as_nightguard", kind = "rule", older_pob_reads = true,
		pattern = "^%+(%d+) to maximum darkness$",
		example = "+3 to Maximum Darkness",
		mods = function(n) return { mod("Nightguard", "BASE", tonumber(n)) } end,
	},
	{
		id = "stealth_detection_range", kind = "info",
		pattern = "^enemies within (%d+) metres have (%d+)%% (%a+) stealth detection range$",
		example = "Enemies within 10 metres have 15% reduced Stealth detection range",
	},
}
